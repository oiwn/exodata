use std::collections::HashMap;

use super::rows::dataframe_to_json;
use crate::components::exoplanets_table::DEFAULT_EXOPLANETS_COLUMNS;
use crate::components::stellarhosts_table::DEFAULT_STELLARHOSTS_COLUMNS;
use crate::server::cache::{
    TableCache, TableCacheValue, TableKind, normalize_table_cache_key_with_exact,
};
use crate::server::handlers::ApiState;
use crate::table::build_column_model;
use exo_types::metadata::ColumnMetadata;
use polars::prelude::*;

/// Result type for table data operations.
pub type TableResult = Result<TableCacheValue, String>;

/// Table configuration for generic data queries.
pub struct TableConfig<'a> {
    pub default_columns: &'a [&'a str],
    /// Columns tried (OR) by the exact filter; empty means the first selected
    /// column.
    pub exact_match_columns: &'a [&'a str],
}

/// Query parameters for paginated table data requests.
pub struct TableQuery {
    pub page: usize,
    pub limit: usize,
    pub sort_by: Option<String>,
    pub order: Option<String>,
    pub selected_columns: Option<Vec<String>>,
    pub filter: Option<String>,
}

pub fn normalize_table_page(page: usize) -> usize {
    if page == 0 { 1 } else { page }
}

/// The query a website table page sends on a plain first visit.
fn default_page_query(
    metadata: &HashMap<String, ColumnMetadata>,
    default_columns: &[&str],
) -> TableQuery {
    let all_columns: Vec<String> = metadata.keys().cloned().collect();
    let selected: Vec<String> =
        default_columns.iter().map(|c| (*c).to_string()).collect();

    TableQuery {
        page: 1,
        limit: 50,
        sort_by: None,
        order: None,
        selected_columns: Some(
            build_column_model(&all_columns, &selected).fetch_columns,
        ),
        filter: None,
    }
}

/// Fill the cache entries used by the default `/stellarhosts` and
/// `/exoplanets` pages.
pub async fn prewarm_default_pages(state: &ApiState) -> Result<(), String> {
    get_stellarhosts_data_cached(
        &state.stellarhosts_df,
        &state.table_cache,
        default_page_query(
            &state.stellarhosts_metadata,
            &DEFAULT_STELLARHOSTS_COLUMNS,
        ),
    )
    .await
    .map_err(|e| format!("stellarhosts default page: {e}"))?;

    get_exoplanets_website_data_cached(
        &state.exoplanets_df,
        &state.table_cache,
        default_page_query(
            &state.exoplanets_metadata,
            &DEFAULT_EXOPLANETS_COLUMNS,
        ),
    )
    .await
    .map_err(|e| format!("exoplanets default page: {e}"))?;

    Ok(())
}

/// Generic table data query with shared pagination/sort/select logic.
pub fn get_table_data(
    df: &DataFrame,
    query: TableQuery,
    config: TableConfig<'_>,
) -> TableResult {
    get_table_data_with_exact(df, query, config, false)
}

/// Generic table data query with an optional exact-name filter mode.
pub fn get_table_data_with_exact(
    df: &DataFrame,
    query: TableQuery,
    config: TableConfig<'_>,
    exact: bool,
) -> TableResult {
    let TableQuery {
        page,
        limit,
        sort_by,
        order,
        selected_columns,
        filter,
    } = query;
    let mut df = df.clone();

    let columns_to_select: Vec<&str> = if let Some(cols) = &selected_columns {
        cols.iter()
            .filter(|col| df.column(col).is_ok())
            .map(|s| s.as_str())
            .collect()
    } else {
        config.default_columns.to_vec()
    };

    if columns_to_select.is_empty() {
        return Err("No valid columns selected".to_string());
    }

    let total_all = df.height();

    if let Some(filter_value) = filter {
        let needle = filter_value.trim().to_lowercase();
        if !needle.is_empty() {
            let filter_columns: Vec<&str> =
                if exact && !config.exact_match_columns.is_empty() {
                    config
                        .exact_match_columns
                        .iter()
                        .filter(|col| df.column(col).is_ok())
                        .copied()
                        .collect()
                } else {
                    columns_to_select.iter().take(1).copied().collect()
                };

            if !filter_columns.is_empty() {
                let mut matched_rows = vec![false; df.height()];
                for filter_column in filter_columns {
                    let series = df.column(filter_column).map_err(|e| {
                        format!("Failed to read filter column: {}", e)
                    })?;
                    let series = if matches!(series.dtype(), DataType::String) {
                        series.clone()
                    } else {
                        series.cast(&DataType::String).map_err(|e| {
                            format!("Failed to cast filter column: {}", e)
                        })?
                    };
                    let utf8 = series.str().map_err(|e| {
                        format!("Failed to read string column: {}", e)
                    })?;
                    for (matched, value) in
                        matched_rows.iter_mut().zip(utf8.iter())
                    {
                        let is_match = value.is_some_and(|s| {
                            if exact {
                                s.trim().to_lowercase() == needle
                            } else {
                                s.to_lowercase().contains(&needle)
                            }
                        });
                        if is_match {
                            *matched = true;
                        }
                    }
                }
                let mask: BooleanChunked = matched_rows.into_iter().collect();
                df = df
                    .filter(&mask)
                    .map_err(|e| format!("Failed to apply filter: {}", e))?;
            }
        }
    }

    df = df
        .select(columns_to_select.clone())
        .map_err(|e| format!("Failed to select columns: {}", e))?;

    if let Some(sort_col) = &sort_by
        && columns_to_select.contains(&sort_col.as_str())
    {
        df = df
            .lazy()
            .filter(col(sort_col).is_not_null())
            .collect()
            .map_err(|e| format!("Failed to filter nulls: {}", e))?;

        let descending = order.as_deref().unwrap_or("asc") == "desc";
        let options =
            SortMultipleOptions::new().with_order_descending(descending);

        df = df
            .sort([sort_col.as_str()], options)
            .map_err(|e| format!("Failed to sort: {}", e))?;
    }

    let total = df.height();
    let page = normalize_table_page(page);
    let offset = (page - 1) * limit;

    if offset < df.height() {
        let end = std::cmp::min(offset + limit, df.height());
        df = df.slice(offset as i64, end - offset);
    } else {
        df = df.slice(0, 0);
    }

    let rows = dataframe_to_json(&df)?;
    let columns: Vec<String> =
        columns_to_select.iter().map(|s| (*s).to_string()).collect();

    Ok(TableCacheValue {
        rows,
        columns,
        total,
        total_all,
    })
}

pub fn get_stellarhosts_data(df: &DataFrame, query: TableQuery) -> TableResult {
    get_stellarhosts_data_with_exact(df, query, false)
}

pub fn get_stellarhosts_data_with_exact(
    df: &DataFrame,
    query: TableQuery,
    exact: bool,
) -> TableResult {
    let default_columns =
        vec!["hostname", "sy_dist", "st_teff", "st_mass", "sy_pnum"];
    get_table_data_with_exact(
        df,
        query,
        TableConfig {
            default_columns: &default_columns,
            exact_match_columns: &[],
        },
        exact,
    )
}

pub fn get_exoplanets_data(df: &DataFrame, query: TableQuery) -> TableResult {
    get_exoplanets_data_with_exact(df, query, false)
}

pub fn get_exoplanets_data_with_exact(
    df: &DataFrame,
    query: TableQuery,
    exact: bool,
) -> TableResult {
    let default_columns = vec![
        "pl_name",
        "hostname",
        "discoverymethod",
        "disc_year",
        "pl_orbper",
        "pl_rade",
        "pl_bmasse",
    ];
    get_table_data_with_exact(
        df,
        query,
        TableConfig {
            default_columns: &default_columns,
            exact_match_columns: &["pl_name", "hostname"],
        },
        exact,
    )
}

fn normalize_exoplanets_website_query(mut query: TableQuery) -> TableQuery {
    if query.sort_by.is_none() {
        query.sort_by = Some("rowupdate".to_string());
        query.order = Some("desc".to_string());
    }
    query
}

pub fn get_exoplanets_website_data(
    df: &DataFrame,
    query: TableQuery,
) -> TableResult {
    get_exoplanets_website_data_with_exact(df, query, false)
}

pub fn get_exoplanets_website_data_with_exact(
    df: &DataFrame,
    query: TableQuery,
    exact: bool,
) -> TableResult {
    let mut query = normalize_exoplanets_website_query(query);
    let mut df = df.clone();
    if query.sort_by.as_deref() == Some("rowupdate") {
        let descending = query.order.as_deref().unwrap_or("asc") == "desc";
        df = df
            .sort(
                ["rowupdate"],
                SortMultipleOptions::new()
                    .with_order_descending(descending)
                    .with_nulls_last(true)
                    .with_maintain_order(true),
            )
            .map_err(|e| format!("Failed to sort update dates: {e}"))?;
        // The date key can be hidden and null dates must survive projection.
        query.sort_by = None;
    }
    if query.selected_columns.is_none() {
        query.selected_columns = Some(
            vec![
                "pl_name",
                "hostname",
                "discoverymethod",
                "disc_year",
                "pl_orbper",
                "pl_rade",
                "pl_bmasse",
                "rowupdate",
            ]
            .into_iter()
            .map(str::to_string)
            .collect(),
        );
    }
    get_exoplanets_data_with_exact(&df, query, exact)
}

pub async fn get_stellarhosts_data_cached(
    df: &DataFrame,
    table_cache: &TableCache,
    query: TableQuery,
) -> TableResult {
    get_stellarhosts_data_cached_with_exact(df, table_cache, query, false).await
}

pub async fn get_stellarhosts_data_cached_with_exact(
    df: &DataFrame,
    table_cache: &TableCache,
    query: TableQuery,
    exact: bool,
) -> TableResult {
    let key = normalize_table_cache_key_with_exact(
        TableKind::StellarHosts,
        query.page,
        query.limit,
        query.sort_by.clone(),
        query.order.clone(),
        query.selected_columns.clone(),
        query.filter.clone(),
        exact,
    );

    if let Some(cached) = table_cache.get(&key).await {
        return Ok(cached);
    }

    let df = df.clone();
    let value = tokio::task::spawn_blocking(move || {
        get_stellarhosts_data_with_exact(&df, query, exact)
    })
    .await
    .map_err(|e| format!("Failed to join stellarhosts blocking task: {}", e))??;

    table_cache.insert(key, value.clone()).await;

    Ok(value)
}

pub async fn get_exoplanets_data_cached(
    df: &DataFrame,
    table_cache: &TableCache,
    query: TableQuery,
) -> TableResult {
    get_exoplanets_data_cached_impl(df, table_cache, query, false, false).await
}

pub async fn get_exoplanets_data_cached_with_exact(
    df: &DataFrame,
    table_cache: &TableCache,
    query: TableQuery,
    exact: bool,
) -> TableResult {
    get_exoplanets_data_cached_impl(df, table_cache, query, false, exact).await
}

pub async fn get_exoplanets_website_data_cached(
    df: &DataFrame,
    table_cache: &TableCache,
    query: TableQuery,
) -> TableResult {
    get_exoplanets_data_cached_impl(
        df,
        table_cache,
        normalize_exoplanets_website_query(query),
        true,
        false,
    )
    .await
}

pub async fn get_exoplanets_website_data_cached_with_exact(
    df: &DataFrame,
    table_cache: &TableCache,
    query: TableQuery,
    exact: bool,
) -> TableResult {
    get_exoplanets_data_cached_impl(
        df,
        table_cache,
        normalize_exoplanets_website_query(query),
        true,
        exact,
    )
    .await
}

async fn get_exoplanets_data_cached_impl(
    df: &DataFrame,
    table_cache: &TableCache,
    query: TableQuery,
    website: bool,
    exact: bool,
) -> TableResult {
    let key = normalize_table_cache_key_with_exact(
        if website {
            TableKind::ExoplanetsWebsite
        } else {
            TableKind::Exoplanets
        },
        query.page,
        query.limit,
        query.sort_by.clone(),
        query.order.clone(),
        query.selected_columns.clone(),
        query.filter.clone(),
        exact,
    );

    if let Some(cached) = table_cache.get(&key).await {
        tracing::debug!("exoplanets cache hit: {key:?}");
        return Ok(cached);
    }

    tracing::debug!("exoplanets cache miss: {key:?}");

    let df = df.clone();
    let value = tokio::task::spawn_blocking(move || {
        if website {
            get_exoplanets_website_data_with_exact(&df, query, exact)
        } else {
            get_exoplanets_data_with_exact(&df, query, exact)
        }
    })
    .await
    .map_err(|e| format!("Failed to join exoplanets blocking task: {}", e))??;

    table_cache.insert(key, value.clone()).await;

    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_exoplanets_df() -> DataFrame {
        df! {
            "pl_name" => &["Kepler-55 b", "Kepler-55 c", "Kepler-550 b"],
            "hostname" => &["Kepler-55", "Kepler-55", "Kepler-550"],
            "discoverymethod" => &["Transit", "Transit", "Transit"],
        }
        .unwrap()
    }

    fn name_filter_query(filter: &str) -> TableQuery {
        TableQuery {
            page: 1,
            limit: 50,
            sort_by: None,
            order: None,
            selected_columns: Some(vec!["pl_name".to_string()]),
            filter: Some(filter.to_string()),
        }
    }

    #[test]
    fn exact_filter_matches_planet_or_host_name() {
        let df = tiny_exoplanets_df();
        let result = get_exoplanets_data_with_exact(
            &df,
            name_filter_query("Kepler-55"),
            true,
        )
        .unwrap();

        assert_eq!(result.total, 2);
        let names: Vec<_> = result
            .rows
            .iter()
            .map(|row| row["pl_name"].as_str().unwrap())
            .collect();
        assert!(names.contains(&"Kepler-55 b"));
        assert!(names.contains(&"Kepler-55 c"));
        assert!(!names.contains(&"Kepler-550 b"));
    }

    #[test]
    fn exact_filter_is_trimmed_and_case_insensitive() {
        let df = tiny_exoplanets_df();
        let result = get_exoplanets_data_with_exact(
            &df,
            name_filter_query("  kepler-55 B "),
            true,
        )
        .unwrap();

        assert_eq!(result.total, 1);
        assert_eq!(result.rows[0]["pl_name"], "Kepler-55 b");
    }

    #[test]
    fn default_filter_still_matches_substrings() {
        let df = tiny_exoplanets_df();
        let result = get_exoplanets_data_with_exact(
            &df,
            name_filter_query("Kepler-55"),
            false,
        )
        .unwrap();

        assert_eq!(result.total, 3);
        assert!(
            result
                .rows
                .iter()
                .any(|row| row["pl_name"] == "Kepler-55 b")
        );
        assert!(
            result
                .rows
                .iter()
                .any(|row| row["pl_name"] == "Kepler-550 b")
        );
    }
}
