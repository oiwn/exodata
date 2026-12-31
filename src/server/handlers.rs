// REST API handlers for the exoplanets catalog
// These handlers use the shared business logic from common.rs

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    extract::{OriginalUri, Path as AxumPath, Query, State},
    http::{Request, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Json},
    routing::get,
};
use exo_core::highlights::HighlightIndex;
use exo_types::metadata::ColumnMetadata;
use polars::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::{IntoParams, OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;

use super::data::{exports, insights, sql, tables};
use super::functions::{DataStats, NewsArticle};
use crate::metadata_helpers::encode_path_segment;
use crate::server::cache::{HostDetailCache, InsightCache, TableCache};

#[derive(Debug, Clone)]
pub struct ApiState {
    pub site_url: Arc<String>,
    pub sitemap_index_xml: Arc<String>,
    pub sitemap_static_xml: Arc<String>,
    pub sitemap_entity_xml: Arc<HashMap<String, Arc<String>>>,
    pub atom_feed_xml: Arc<String>,
    pub stellarhosts_df: Arc<DataFrame>,
    pub exoplanets_df: Arc<DataFrame>,
    pub stellarhosts_metadata: Arc<HashMap<String, ColumnMetadata>>,
    pub exoplanets_metadata: Arc<HashMap<String, ColumnMetadata>>,
    pub overview_stats: Arc<DataStats>,
    pub highlights: Arc<HighlightIndex>,
    pub table_cache: TableCache,
    pub host_detail_cache: HostDetailCache,
    pub insight_cache: InsightCache,
    pub host_descriptions: Arc<HashMap<String, String>>,
    /// Published news articles, newest first.
    pub news: Arc<Vec<NewsArticle>>,
}

/// Generic query parameters for data endpoints
/// Column-agnostic design - works with any table
#[derive(Debug, Deserialize, Serialize, IntoParams)]
pub struct QueryParams {
    /// Page number (1-indexed, default: 1)
    #[param(example = 1)]
    pub page: Option<usize>,
    /// Number of rows per page (default: 50, max: 1000)
    #[param(example = 50)]
    pub limit: Option<usize>,
    /// Column name to sort by
    #[param(example = "hostname")]
    pub sort_by: Option<String>,
    /// Sort order: "asc" or "desc" (default: "asc")
    #[param(example = "asc")]
    pub order: Option<String>,
    /// Comma-separated list of columns to return
    #[param(example = "hostname,sy_dist,st_teff")]
    pub columns: Option<String>,
    /// Text filter applied to the first selected column
    #[param(example = "Kepler")]
    pub filter: Option<String>,
}

/// Response structure for paginated data
#[derive(Debug, Serialize, ToSchema)]
pub struct ApiResponse {
    /// Array of row objects
    #[schema(value_type = Vec<Object>)]
    pub data: Vec<Value>,
    /// Total rows matching query (after filtering, before pagination)
    #[schema(example = 5000)]
    pub total: usize,
    /// Total rows in entire dataset (unfiltered)
    #[schema(example = 5000)]
    pub total_all: usize,
    /// Current page number
    #[schema(example = 1)]
    pub page: usize,
    /// Rows per page
    #[schema(example = 50)]
    pub limit: usize,
    /// Column names in the response
    #[schema(example = json!(["hostname", "sy_dist", "st_teff"]))]
    pub columns: Vec<String>,
}

/// Response structure for schema endpoint
#[derive(Debug, Serialize, ToSchema)]
pub struct SchemaResponse {
    /// List of columns with their metadata
    pub columns: Vec<ColumnInfo>,
    /// Total rows in the table
    #[schema(example = 5000)]
    pub total_rows: usize,
}

/// Column metadata information
#[derive(Debug, Serialize, ToSchema)]
pub struct ColumnInfo {
    /// Column name
    #[schema(example = "hostname")]
    pub name: String,
    /// Data type (e.g., "String", "Float64", "Int64")
    #[schema(example = "String")]
    pub data_type: String,
    /// Human-readable description of the column
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Host star name")]
    pub description: Option<String>,
    /// Unit of measurement (if applicable)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "parsec")]
    pub unit: Option<String>,
    /// Source datatype as declared in the column metadata file (if available)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "double")]
    pub source_datatype: Option<String>,
}

/// Query parameters for SQL endpoint
#[derive(Debug, Deserialize, Serialize, IntoParams)]
pub struct SqlQueryParams {
    /// SQL query to execute (SELECT only)
    #[param(
        example = "SELECT pl_name, hostname, disc_year FROM exoplanets LIMIT 10"
    )]
    pub sql: String,
    /// Maximum number of rows to return (default: 1000, max: 10000)
    #[param(example = 1000)]
    pub limit: Option<usize>,
}

/// Response structure for SQL query
#[derive(Debug, Serialize, ToSchema)]
pub struct SqlResponse {
    /// Array of row objects
    #[schema(value_type = Vec<Object>)]
    pub data: Vec<Value>,
    /// Number of rows returned
    #[schema(example = 100)]
    pub rows: usize,
    /// Column names in the result
    #[schema(example = json!(["pl_name", "hostname", "disc_year"]))]
    pub columns: Vec<String>,
    /// The SQL query that was executed
    pub query: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct InsightMetaResponse {
    pub slug: String,
    pub title: String,
    pub category: String,
    pub description: String,
    pub kind: String,
    pub limit: usize,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct InsightResponse {
    pub meta: InsightMetaResponse,
    #[schema(value_type = Vec<Object>)]
    pub data: Vec<Value>,
    pub rows: usize,
    pub columns: Vec<String>,
}

/// OpenAPI documentation for the Exoplanets Catalog REST API
#[derive(OpenApi)]
#[openapi(
    info(
        title = "Exoplanets Catalog API",
        version = "1.0.0",
        description = "REST API for querying the NASA Exoplanet Archive data. Provides access to stellar hosts and exoplanets with pagination, sorting, and column selection.",
        license(name = "MIT", url = "https://opensource.org/licenses/MIT"),
    ),
    paths(
        get_stellarhosts,
        get_exoplanets,
        get_stellarhosts_schema,
        get_exoplanets_schema,
        execute_sql,
        get_insights,
        get_insight,
    ),
    components(
        schemas(ApiResponse, SchemaResponse, ColumnInfo, SqlResponse, InsightMetaResponse, InsightResponse)
    ),
    tags(
        (name = "data", description = "Data query endpoints"),
        (name = "schema", description = "Schema information endpoints"),
        (name = "sql", description = "SQL query endpoint"),
        (name = "insights", description = "Curated insight endpoints")
    )
)]
pub struct ApiDoc;

pub fn api_routes(state: ApiState) -> Router {
    Router::new()
        .route("/stellarhosts", get(get_stellarhosts))
        .route("/exoplanets", get(get_exoplanets))
        .route("/stellarhosts/schema", get(get_stellarhosts_schema))
        .route("/exoplanets/schema", get(get_exoplanets_schema))
        .route("/query", get(execute_sql))
        .route("/insights", get(get_insights))
        .route("/insights/{slug}", get(get_insight))
        .with_state(state)
}

pub fn site_routes(state: ApiState) -> Router {
    let mut router = Router::new()
        .route("/sitemap-index.xml", get(get_sitemap_index))
        .route("/sitemap-static.xml", get(get_sitemap_static))
        .route("/news/feed.xml", get(get_news_feed));

    for filename in state.sitemap_entity_xml.keys() {
        router = router.route(&format!("/{filename}"), get(get_sitemap_entity));
    }

    router.with_state(state)
}

/// Returns the Swagger UI router (should be mounted at root level, not nested)
pub fn swagger_ui() -> SwaggerUi {
    SwaggerUi::new("/swagger-ui").url("/rest/openapi.json", ApiDoc::openapi())
}

async fn serve_xml(xml: Arc<String>) -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        xml.as_str().to_owned(),
    )
}

pub async fn get_sitemap_index(
    State(state): State<ApiState>,
) -> impl IntoResponse {
    serve_xml(state.sitemap_index_xml).await
}

pub async fn get_sitemap_static(
    State(state): State<ApiState>,
) -> impl IntoResponse {
    serve_xml(state.sitemap_static_xml).await
}

pub async fn get_sitemap_entity(
    State(state): State<ApiState>,
    OriginalUri(uri): OriginalUri,
) -> impl IntoResponse {
    let filename = uri.path().trim_start_matches('/');
    match state.sitemap_entity_xml.get(filename) {
        Some(xml) => serve_xml(xml.clone()).await.into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

pub async fn get_news_feed(State(state): State<ApiState>) -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/atom+xml; charset=utf-8")],
        state.atom_feed_xml.as_str().to_owned(),
    )
}

pub async fn detail_export_middleware(
    State(state): State<ApiState>,
    request: Request<Body>,
    next: Next,
) -> axum::response::Response {
    if let Some((entity, name, format)) =
        parse_detail_export_path(request.uri().path())
    {
        tracing::info!(
            "serving detail export: path={} name={} format={}",
            request.uri().path(),
            name,
            format.extension()
        );
        return match entity {
            exports::ExportEntity::StellarHost => {
                download_stellarhost(state, name, format).await
            }
            exports::ExportEntity::Exoplanet => {
                download_exoplanet(state, name, format)
            }
        };
    }

    next.run(request).await
}

async fn download_stellarhost(
    state: ApiState,
    hostname: String,
    format: exports::ExportFormat,
) -> axum::response::Response {
    match exports::export_stellarhost(
        &state.stellarhosts_df,
        &state.host_detail_cache,
        &state.stellarhosts_metadata,
        state.site_url.as_str(),
        &hostname,
        format,
    )
    .await
    {
        Ok(export) => export_response(export),
        Err(error) => export_error_response(error),
    }
}

fn download_exoplanet(
    state: ApiState,
    pl_name: String,
    format: exports::ExportFormat,
) -> axum::response::Response {
    match exports::export_exoplanet(
        &state.exoplanets_df,
        &state.exoplanets_metadata,
        state.site_url.as_str(),
        &pl_name,
        format,
    ) {
        Ok(export) => export_response(export),
        Err(error) => export_error_response(error),
    }
}

fn parse_detail_export_path(
    path: &str,
) -> Option<(exports::ExportEntity, String, exports::ExportFormat)> {
    let (entity, name_with_suffix) = path
        .strip_prefix("/stellarhosts/")
        .map(|name| (exports::ExportEntity::StellarHost, name))
        .or_else(|| {
            path.strip_prefix("/exoplanets/")
                .map(|name| (exports::ExportEntity::Exoplanet, name))
        })?;

    if name_with_suffix.contains('/') {
        return None;
    }

    let (encoded_name, format) =
        if let Some(name) = name_with_suffix.strip_suffix(".json") {
            (name, exports::ExportFormat::Json)
        } else {
            let name = name_with_suffix.strip_suffix(".csv")?;
            (name, exports::ExportFormat::Csv)
        };

    let name = percent_encoding::percent_decode_str(encoded_name)
        .decode_utf8_lossy()
        .into_owned();

    Some((entity, name, format))
}

fn export_response(export: exports::DetailExport) -> axum::response::Response {
    (
        [
            (header::CONTENT_TYPE, export.mime_type.to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{}\"", export.filename),
            ),
        ],
        export.content,
    )
        .into_response()
}

fn export_error_response(error: String) -> axum::response::Response {
    if error.contains("not found") {
        StatusCode::NOT_FOUND.into_response()
    } else {
        tracing::error!("Failed to build detail export: {error}");
        StatusCode::INTERNAL_SERVER_ERROR.into_response()
    }
}

/// Get stellar hosts data
///
/// Returns paginated stellar host data with optional sorting and column selection.
/// Default columns: hostname, sy_dist, st_teff, st_mass, sy_pnum
#[utoipa::path(
    get,
    path = "/rest/stellarhosts",
    params(QueryParams),
    responses(
        (status = 200, description = "Stellar hosts data", body = ApiResponse),
        (status = 500, description = "Internal server error")
    ),
    tag = "data"
)]
pub async fn get_stellarhosts(
    State(state): State<ApiState>,
    Query(params): Query<QueryParams>,
) -> Result<Json<ApiResponse>, StatusCode> {
    let page = tables::normalize_table_page(params.page.unwrap_or(1));
    let limit = params.limit.unwrap_or(50).min(1000); // Cap at 1000

    // Parse columns parameter
    let selected_columns = params.columns.map(|s| {
        s.split(',')
            .map(|col| col.trim().to_string())
            .collect::<Vec<_>>()
    });

    // Use shared business logic from common.rs
    let value = tables::get_stellarhosts_data_cached(
        &state.stellarhosts_df,
        &state.table_cache,
        tables::TableQuery {
            page,
            limit,
            sort_by: params.sort_by,
            order: params.order,
            selected_columns,
            filter: params.filter,
        },
    )
    .await
    .map_err(|e| {
        tracing::error!("Failed to get stellarhosts data: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(ApiResponse {
        data: value.rows,
        total: value.total,
        total_all: value.total_all,
        page,
        limit,
        columns: value.columns,
    }))
}

/// Get exoplanets data
///
/// Returns paginated exoplanet data with optional sorting and column selection.
/// Default columns: pl_name, hostname, discoverymethod, disc_year, pl_orbper, pl_rade, pl_bmasse
#[utoipa::path(
    get,
    path = "/rest/exoplanets",
    params(QueryParams),
    responses(
        (status = 200, description = "Exoplanets data", body = ApiResponse),
        (status = 500, description = "Internal server error")
    ),
    tag = "data"
)]
pub async fn get_exoplanets(
    State(state): State<ApiState>,
    Query(params): Query<QueryParams>,
) -> Result<Json<ApiResponse>, StatusCode> {
    let page = tables::normalize_table_page(params.page.unwrap_or(1));
    let limit = params.limit.unwrap_or(50).min(1000); // Cap at 1000

    // Parse columns parameter
    let selected_columns = params.columns.map(|s| {
        s.split(',')
            .map(|col| col.trim().to_string())
            .collect::<Vec<_>>()
    });

    // Use shared business logic from common.rs
    let value = tables::get_exoplanets_data_cached(
        &state.exoplanets_df,
        &state.table_cache,
        tables::TableQuery {
            page,
            limit,
            sort_by: params.sort_by,
            order: params.order,
            selected_columns,
            filter: params.filter,
        },
    )
    .await
    .map_err(|e| {
        tracing::error!("Failed to get exoplanets data: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(ApiResponse {
        data: value.rows,
        total: value.total,
        total_all: value.total_all,
        page,
        limit,
        columns: value.columns,
    }))
}

/// Get stellar hosts schema
///
/// Returns column metadata for the stellar hosts table including column names,
/// data types, descriptions, and units.
#[utoipa::path(
    get,
    path = "/rest/stellarhosts/schema",
    responses(
        (status = 200, description = "Stellar hosts schema", body = SchemaResponse)
    ),
    tag = "schema"
)]
pub async fn get_stellarhosts_schema(
    State(state): State<ApiState>,
) -> Json<SchemaResponse> {
    Json(build_schema_response(
        "stellarhosts",
        &state.stellarhosts_df,
        &state.stellarhosts_metadata,
    ))
}

/// Get exoplanets schema
///
/// Returns column metadata for the exoplanets table including column names,
/// data types, descriptions, and units.
#[utoipa::path(
    get,
    path = "/rest/exoplanets/schema",
    responses(
        (status = 200, description = "Exoplanets schema", body = SchemaResponse)
    ),
    tag = "schema"
)]
pub async fn get_exoplanets_schema(
    State(state): State<ApiState>,
) -> Json<SchemaResponse> {
    Json(build_schema_response(
        "exoplanets",
        &state.exoplanets_df,
        &state.exoplanets_metadata,
    ))
}

/// Execute a SQL query against the registered tables.
///
/// Tables: stellarhosts, exoplanets
#[utoipa::path(
    get,
    path = "/rest/query",
    params(SqlQueryParams),
    responses(
        (status = 200, description = "SQL query result", body = SqlResponse),
        (status = 400, description = "Invalid SQL query"),
        (status = 408, description = "SQL query timed out"),
        (status = 500, description = "Internal server error")
    ),
    tag = "sql"
)]
pub async fn execute_sql(
    State(state): State<ApiState>,
    Query(params): Query<SqlQueryParams>,
) -> Result<Json<SqlResponse>, StatusCode> {
    let limit = params.limit.unwrap_or(1000).min(10000);
    let result = sql::execute_catalog_sql(
        state.stellarhosts_df.clone(),
        state.exoplanets_df.clone(),
        params.sql,
        limit,
    )
    .await
    .map_err(sql_error_status)?;

    Ok(Json(SqlResponse {
        data: result.data,
        rows: result.rows,
        columns: result.columns,
        query: result.query,
    }))
}

#[utoipa::path(
    get,
    path = "/rest/insights",
    responses(
        (status = 200, description = "Available curated insights", body = Vec<InsightMetaResponse>)
    ),
    tag = "insights"
)]
pub async fn get_insights() -> Json<Vec<InsightMetaResponse>> {
    Json(
        exo_core::insights::INSIGHTS
            .iter()
            .map(|def| insight_meta_response(def.meta))
            .collect(),
    )
}

#[utoipa::path(
    get,
    path = "/rest/insights/{slug}",
    params(
        ("slug" = String, Path, description = "Insight slug")
    ),
    responses(
        (status = 200, description = "Curated insight result", body = InsightResponse),
        (status = 404, description = "Unknown insight slug"),
        (status = 500, description = "Internal server error")
    ),
    tag = "insights"
)]
pub async fn get_insight(
    State(state): State<ApiState>,
    AxumPath(slug): AxumPath<String>,
) -> Result<Json<InsightResponse>, StatusCode> {
    let def =
        exo_core::insights::find_insight(&slug).ok_or(StatusCode::NOT_FOUND)?;
    let value = insights::get_insight_cached(
        &state.stellarhosts_df,
        &state.exoplanets_df,
        &state.insight_cache,
        &slug,
    )
    .await
    .map_err(|e| {
        tracing::error!("Failed to get insight {}: {}", slug, e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(InsightResponse {
        meta: insight_meta_response(def.meta),
        data: value.rows,
        rows: value.total,
        columns: value.columns,
    }))
}

fn insight_meta_response(
    meta: &'static exo_types::insights::InsightMeta,
) -> InsightMetaResponse {
    InsightMetaResponse {
        slug: meta.slug.to_string(),
        title: meta.title.to_string(),
        category: meta.category.to_string(),
        description: meta.description.to_string(),
        kind: meta.kind.to_string(),
        limit: meta.limit,
    }
}

fn sql_error_status(error: sql::CatalogSqlError) -> StatusCode {
    match error {
        sql::CatalogSqlError::Timeout => {
            tracing::warn!("SQL query timed out");
            StatusCode::REQUEST_TIMEOUT
        }
        sql::CatalogSqlError::Join(error) => {
            tracing::error!("{error}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
        error => {
            tracing::warn!("SQL query failed: {error}");
            StatusCode::BAD_REQUEST
        }
    }
}

fn build_schema_response(
    table: &str,
    df: &DataFrame,
    metadata: &HashMap<String, ColumnMetadata>,
) -> SchemaResponse {
    let description = sql::describe_catalog(table, df, metadata, None)
        .expect("describe_catalog with None columns cannot fail");

    SchemaResponse {
        columns: description
            .columns
            .into_iter()
            .map(|column| ColumnInfo {
                name: column.name,
                data_type: column.data_type,
                description: column.description,
                unit: column.unit,
                source_datatype: column.source_datatype,
            })
            .collect(),
        total_rows: description.total_rows,
    }
}

const SITEMAP_CHUNK_SIZE: usize = 1_000;

pub struct SitemapSet {
    pub index: String,
    pub static_pages: String,
    pub entity_sitemaps: BTreeMap<String, String>,
}

struct SitemapEntry {
    loc: String,
    lastmod: Option<String>,
}

struct SitemapDocument {
    filename: String,
    xml: String,
    lastmod: Option<String>,
}

pub fn build_sitemaps(
    site_url: &str,
    stellarhosts_df: &DataFrame,
    exoplanets_df: &DataFrame,
    news: &[NewsArticle],
) -> Result<SitemapSet, String> {
    let site_url = site_url.trim_end_matches('/');

    let exoplanet_lastmods = build_lastmod_map(exoplanets_df, "pl_name");
    let stellarhost_lastmods = build_lastmod_map(exoplanets_df, "hostname");
    let static_entries = build_static_urls(site_url)
        .into_iter()
        .map(|loc| SitemapEntry { loc, lastmod: None })
        .chain(build_news_entries(site_url, news))
        .collect::<Vec<_>>();
    let stellarhost_entries = build_detail_entries(
        stellarhosts_df,
        "hostname",
        site_url,
        "/stellarhosts/",
        &stellarhost_lastmods,
    )?;
    let exoplanet_entries = build_detail_entries(
        exoplanets_df,
        "pl_name",
        site_url,
        "/exoplanets/",
        &exoplanet_lastmods,
    )?;
    let stellarhost_documents =
        build_chunked_sitemaps("stellarhosts", &stellarhost_entries);
    let exoplanet_documents =
        build_chunked_sitemaps("exoplanets", &exoplanet_entries);

    let mut index_entries = vec![(
        "sitemap-static.xml".to_string(),
        max_lastmod(&static_entries),
    )];
    let mut entity_sitemaps = BTreeMap::new();
    for document in stellarhost_documents.into_iter().chain(exoplanet_documents) {
        index_entries.push((document.filename.clone(), document.lastmod));
        entity_sitemaps.insert(document.filename, document.xml);
    }

    Ok(SitemapSet {
        index: render_sitemap_index(site_url, &index_entries),
        static_pages: render_urlset(&static_entries),
        entity_sitemaps,
    })
}

const ATOM_FEED_TITLE: &str = "Exodata news";
const ATOM_FEED_AUTHOR: &str = "Exodata";

pub fn build_atom_feed(site_url: &str, news: &[NewsArticle]) -> String {
    let site_url = site_url.trim_end_matches('/');
    let feed_url = format!("{site_url}/news/feed.xml");
    let news_url = format!("{site_url}/news");
    let updated = news
        .iter()
        .map(|article| article.summary.date.as_str())
        .max()
        .map(|date| format!("{date}T00:00:00Z"))
        .unwrap_or_else(|| "1970-01-01T00:00:00Z".to_string());

    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
    xml.push_str("<feed xmlns=\"http://www.w3.org/2005/Atom\">\n");
    xml.push_str(&format!(
        "  <title>{}</title>\n",
        escape_xml(ATOM_FEED_TITLE)
    ));
    xml.push_str(&format!("  <id>{}</id>\n", escape_xml(&feed_url)));
    xml.push_str(&format!(
        "  <link rel=\"self\" type=\"application/atom+xml\" href=\"{}\"/>\n",
        escape_xml(&feed_url)
    ));
    xml.push_str(&format!(
        "  <link rel=\"alternate\" type=\"text/html\" href=\"{}\"/>\n",
        escape_xml(&news_url)
    ));
    xml.push_str(&format!("  <updated>{}</updated>\n", escape_xml(&updated)));
    xml.push_str(&format!(
        "  <author>\n    <name>{}</name>\n  </author>\n",
        escape_xml(ATOM_FEED_AUTHOR)
    ));

    for article in news {
        let article_url = format!("{site_url}/news/{}", article.summary.slug);
        let timestamp = format!("{}T00:00:00Z", article.summary.date);
        xml.push_str("  <entry>\n");
        xml.push_str(&format!(
            "    <title>{}</title>\n",
            escape_xml(&article.summary.title)
        ));
        xml.push_str(&format!("    <id>{}</id>\n", escape_xml(&article_url)));
        xml.push_str(&format!(
            "    <link rel=\"alternate\" type=\"text/html\" href=\"{}\"/>\n",
            escape_xml(&article_url)
        ));
        xml.push_str(&format!(
            "    <updated>{}</updated>\n",
            escape_xml(&timestamp)
        ));
        xml.push_str(&format!(
            "    <published>{}</published>\n",
            escape_xml(&timestamp)
        ));
        xml.push_str(&format!(
            "    <summary>{}</summary>\n",
            escape_xml(&article.summary.summary)
        ));
        xml.push_str("  </entry>\n");
    }

    xml.push_str("</feed>\n");
    xml
}

/// `/news` (dated by its newest article) and one entry per article.
fn build_news_entries(site_url: &str, news: &[NewsArticle]) -> Vec<SitemapEntry> {
    let index = SitemapEntry {
        loc: format!("{site_url}/news"),
        lastmod: news
            .iter()
            .map(|article| article.summary.date.clone())
            .max(),
    };
    std::iter::once(index)
        .chain(news.iter().map(|article| SitemapEntry {
            loc: format!("{site_url}/news/{}", article.summary.slug),
            lastmod: Some(article.summary.date.clone()),
        }))
        .collect()
}

fn build_static_urls(site_url: &str) -> Vec<String> {
    let mut urls = vec![
        format!("{site_url}/"),
        format!("{site_url}/zh-CN"),
        format!("{site_url}/ja"),
        format!("{site_url}/docs"),
        format!("{site_url}/docs/cli"),
        format!("{site_url}/docs/api"),
        format!("{site_url}/docs/mcp"),
        format!("{site_url}/stellarhosts"),
        format!("{site_url}/exoplanets"),
        format!("{site_url}/insights"),
        format!(
            "{site_url}{}",
            crate::components::insights::EARTH_LIKE_PLANETS_PATH
        ),
        format!(
            "{site_url}{}",
            crate::components::insights::EXOMOON_HOSTS_PATH
        ),
    ];
    urls.extend(
        exo_core::insights::INSIGHTS
            .iter()
            .map(|def| format!("{site_url}/insights/{}", def.meta.slug)),
    );
    urls.push(format!("{site_url}/learn"));
    urls.push(format!("{site_url}/learn/methods"));
    urls.extend(crate::components::learn::methods::PAGES.iter().map(|page| {
        format!(
            "{site_url}{}",
            crate::components::learn::method_path(page.slug)
        )
    }));
    urls.push(format!("{site_url}/learn/stars"));
    urls.extend(crate::components::learn::stars::PAGES.iter().map(|page| {
        format!(
            "{site_url}{}",
            crate::components::learn::star_path(page.slug)
        )
    }));
    urls.push(format!("{site_url}/learn/glossary"));
    urls.push(format!("{site_url}/learn/worlds"));
    urls
}

fn build_chunked_sitemaps(
    slug: &str,
    entries: &[SitemapEntry],
) -> Vec<SitemapDocument> {
    entries
        .chunks(SITEMAP_CHUNK_SIZE)
        .enumerate()
        .map(|(idx, chunk)| SitemapDocument {
            filename: format!("sitemap-{slug}-{}.xml", idx + 1),
            xml: render_urlset(chunk),
            lastmod: max_lastmod(chunk),
        })
        .collect()
}

fn max_lastmod(entries: &[SitemapEntry]) -> Option<String> {
    entries
        .iter()
        .filter_map(|entry| entry.lastmod.as_deref())
        .max()
        .map(str::to_string)
}

fn render_sitemap_index(
    site_url: &str,
    entries: &[(String, Option<String>)],
) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<sitemapindex xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );

    for (filename, lastmod) in entries {
        xml.push_str("  <sitemap>\n");
        xml.push_str(&format!("    <loc>{site_url}/{filename}</loc>\n"));
        if let Some(lastmod) = lastmod {
            xml.push_str(&format!(
                "    <lastmod>{}</lastmod>\n",
                escape_xml(lastmod)
            ));
        }
        xml.push_str("  </sitemap>\n");
    }

    xml.push_str("</sitemapindex>\n");
    xml
}

fn render_urlset(entries: &[SitemapEntry]) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );

    for entry in entries {
        xml.push_str("  <url>\n");
        xml.push_str(&format!("    <loc>{}</loc>\n", escape_xml(&entry.loc)));
        if let Some(lastmod) = &entry.lastmod {
            xml.push_str(&format!(
                "    <lastmod>{}</lastmod>\n",
                escape_xml(lastmod)
            ));
        }
        xml.push_str("  </url>\n");
    }

    xml.push_str("</urlset>\n");
    xml
}

fn build_lastmod_map(
    df: &DataFrame,
    key_column: &str,
) -> BTreeMap<String, String> {
    let mut lastmods = BTreeMap::new();
    let (Ok(key_column), Ok(update_column)) =
        (df.column(key_column), df.column("rowupdate"))
    else {
        return lastmods;
    };
    let keys = key_column.as_materialized_series();
    let updates = update_column.as_materialized_series();
    let (Ok(keys), Ok(updates)) = (keys.str(), updates.str()) else {
        return lastmods;
    };

    for idx in 0..keys.len().min(updates.len()) {
        let Some(key) = keys.get(idx) else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let Some(update) = updates.get(idx) else {
            continue;
        };
        let update = update.trim();
        if update.is_empty() {
            continue;
        }
        lastmods
            .entry(key.to_string())
            .and_modify(|current: &mut String| {
                if update > current.as_str() {
                    *current = update.to_string();
                }
            })
            .or_insert_with(|| update.to_string());
    }

    lastmods
}

fn build_detail_entries(
    df: &DataFrame,
    column_name: &str,
    site_url: &str,
    route_prefix: &str,
    lastmods: &BTreeMap<String, String>,
) -> Result<Vec<SitemapEntry>, String> {
    let column = df
        .column(column_name)
        .map_err(|e| format!("Missing sitemap column '{column_name}': {e}"))?;
    let series = column.as_materialized_series();

    let mut unique_values = BTreeSet::new();
    for idx in 0..series.len() {
        if let Ok(value) = series.str_value(idx) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                unique_values.insert(trimmed.to_string());
            }
        }
    }

    Ok(unique_values
        .into_iter()
        .map(|value| SitemapEntry {
            loc: format!(
                "{site_url}{route_prefix}{}",
                encode_path_segment(&value)
            ),
            lastmod: lastmods.get(&value).cloned(),
        })
        .collect())
}

fn escape_xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
