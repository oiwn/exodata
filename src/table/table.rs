use crate::i18n::*;
use crate::locale::localized_path;
use crate::metadata_helpers::encode_path_segment;
use crate::server::functions::TableData;
use crate::table::references::{is_reference_column, parse_reference_link};
use crate::table::{ColumnGroup, TableQueryState};
use exo_types::metadata::ColumnMetadata;
use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use leptos::serde_json::Value;
use leptos_i18n::td_string;
use leptos_router::components::A;
use std::collections::HashMap;

const MISSING_VALUE_MARKER: &str = "—";
const MISSING_VALUE_LABEL: &str = "no value";

#[component]
fn MissingValue() -> impl IntoView {
    view! {
        <span
            class="catalog-table-missing"
            title=MISSING_VALUE_LABEL
            aria-label=MISSING_VALUE_LABEL
        >
            {MISSING_VALUE_MARKER}
        </span>
    }
}

#[component]
fn MeasurementCell(
    value: String,
    err1: Option<String>,
    err2: Option<String>,
    lim_present: bool,
    missing: bool,
    sticky: bool,
) -> impl IntoView {
    let lim_class = if lim_present {
        "bg-amber-500/10 border-amber-500/30 border-l"
    } else {
        ""
    };
    let sticky_class = if sticky {
        " catalog-table-sticky-col"
    } else {
        ""
    };
    let value_view = if missing {
        view! { <MissingValue/> }.into_any()
    } else {
        view! { <span>{value}</span> }.into_any()
    };

    view! {
        <td class=format!(
            "catalog-table-cell catalog-table-cell--numeric catalog-table-cell--measurement{sticky_class} {lim_class}"
        )>
            <div class="flex items-center justify-end gap-1">
                <div class="catalog-table-errors">
                    {err1.as_ref().map(|v| {
                        view! { <span class="-translate-y-0.5">{"+"}{v.clone()}</span> }
                    })}
                    {err2.as_ref().map(|v| {
                        view! { <span class="translate-y-0.5">{"-"}{v.clone()}</span> }
                    })}
                </div>
                {value_view}
            </div>
        </td>
    }
}

#[component]
pub fn Table(
    data: TableData,
    on_sort: Callback<String>,
    current_sort_column: Option<String>,
    current_sort_order: String,
    column_metadata: HashMap<String, ColumnMetadata>,
    /// Localize only the eight default exoplanet display headings.
    #[prop(optional)]
    exoplanet_headings: bool,
    #[prop(optional)] column_descriptions: Option<HashMap<String, String>>,
    #[prop(optional)] display_columns: Option<Vec<String>>,
    #[prop(optional)] column_groups: Option<HashMap<String, ColumnGroup>>,
    #[prop(optional)] filter_input: Option<ReadSignal<String>>,
    #[prop(optional)] set_filter_input: Option<WriteSignal<String>>,
    #[prop(optional)] on_filter_commit: Option<Callback<String>>,
    #[prop(optional)] exact_filter: Option<ReadSignal<bool>>,
    #[prop(optional)] on_exact_change: Option<Callback<bool>>,
    /// Column-to-route mapping; cell names are appended as encoded path segments.
    #[prop(optional)]
    column_links: HashMap<String, String>,
) -> impl IntoView {
    let columns = display_columns.unwrap_or_else(|| data.columns.clone());
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();
    let exoplanet_locale = exoplanet_headings.then_some(locale);
    let groups = column_groups.unwrap_or_default();
    let show_filter = filter_input.is_some()
        && set_filter_input.is_some()
        && on_filter_commit.is_some();

    view! {
        <div class="catalog-table-shell">
            <div class="catalog-table-scroll">
                <table class="catalog-table">
                    <thead>
                        <tr>
                            {columns.iter().enumerate().map(|(column_idx, col)| {
                                let col_name = col.clone();
                                let col_display = format_column_name(&col_name, exoplanet_locale);
                                let is_numeric = is_numeric_column(&col_name, &column_metadata);
                                let is_sticky = column_idx == 0;
                                let is_sorted = current_sort_column.as_ref() == Some(&col_name);
                                let sort_indicator = if is_sorted {
                                    if current_sort_order == "asc" {
                                        " ↑"
                                    } else {
                                        " ↓"
                                    }
                                } else {
                                    ""
                                };

                                // Get description for tooltip
                                let description = column_descriptions
                                    .as_ref()
                                    .and_then(|descs| descs.get(&col_name))
                                    .map(|d| d.trim().to_string())
                                    .filter(|d| !d.is_empty())
                                    .or_else(|| {
                                        exoplanet_locale
                                            .and_then(|locale| default_exoplanet_description(&col_name, locale))
                                            .map(str::to_owned)
                                    })
                                    .or_else(|| {
                                        column_metadata
                                            .get(&col_name)
                                            .and_then(|m| m.description.as_deref())
                                            .map(|d| d.trim().to_string())
                                            .filter(|d| !d.is_empty())
                                    });
                                let unit = column_metadata
                                    .get(&col_name)
                                    .and_then(|m| m.unit.as_deref())
                                    .map(|u| u.trim().to_string())
                                    .filter(|u| !u.is_empty());
                                let header_unit = header_unit_label(&col_display, unit.as_deref());
                                let title = build_column_title(description.clone(), unit)
                                    .map(|title| format!("{col_name}: {title}"));
                                let tooltip_id = title.as_ref().map(|_| format!("catalog-column-{col_name}-tooltip"));
                                let tooltip_describedby = tooltip_id.clone();
                                let tooltip_class = if column_idx >= columns.len() / 2 {
                                    "catalog-table-tooltip catalog-table-tooltip--right"
                                } else {
                                    "catalog-table-tooltip"
                                };
                                let mut heading_class = String::from("catalog-table-heading");
                                if is_numeric {
                                    heading_class.push_str(" catalog-table-heading--numeric");
                                }
                                if is_sticky {
                                    heading_class.push_str(" catalog-table-sticky-col");
                                }
                                let aria_sort = if is_sorted {
                                    if current_sort_order == "asc" {
                                        Some("ascending")
                                    } else {
                                        Some("descending")
                                    }
                                } else {
                                    Some("none")
                                };

                                let col_for_click = col_name.clone();
                                let col_for_key = col_name.clone();
                                let on_click = move |_| {
                                    on_sort.run(col_for_click.clone());
                                };

                                view! {
                                    <th
                                        class=heading_class
                                        scope="col"
                                        aria-sort=aria_sort
                                        on:click=on_click
                                        tabindex="0"
                                        aria-describedby=tooltip_describedby
                                        on:keydown=move |event: KeyboardEvent| {
                                            if event.key() == "Enter" || event.key() == " " {
                                                event.prevent_default();
                                                on_sort.run(col_for_key.clone());
                                            }
                                        }
                                    >
                                        <div class="catalog-table-heading__inner">
                                            <span class="whitespace-nowrap">{col_display}</span>
                                            {header_unit.map(|unit| view! {
                                                <span class="catalog-table-unit">{format!("[{unit}]")}</span>
                                            })}
                                            {if is_sorted {
                                                view! { <span class="catalog-table-sort catalog-table-sort--active">{sort_indicator}</span> }.into_any()
                                            } else {
                                                view! { <span class="catalog-table-sort">"↕"</span> }.into_any()
                                            }}
                                            {if description.is_some() {
                                                view! { <span class="catalog-table-info">{"ℹ"}</span> }.into_any()
                                            } else {
                                                view! { <span></span> }.into_any()
                                            }}
                                        </div>
                                        {title.map(|text| view! {
                                            <span id=tooltip_id role="tooltip" class=tooltip_class>{text}</span>
                                        })}
                                    </th>
                                }
                            }).collect::<Vec<_>>()}
                        </tr>
                        {if show_filter {
                            let filter_input = filter_input.unwrap();
                            let set_filter_input = set_filter_input.unwrap();
                            let on_filter_commit = on_filter_commit.unwrap();
                            let commit = move || {
                                let value = filter_input.get().trim().to_string();
                                on_filter_commit.run(value);
                            };
                            let exact_label = t_string!(i18n, table_controls.exact);
                            view! {
                                <tr>
                                    {columns.iter().enumerate().map(|(idx, _)| {
                                        if idx == 0 {
                                            view! {
                                                <th class="catalog-table-filter-cell catalog-table-sticky-col" scope="col">
                                                    <div class="catalog-table-filter-controls">
                                                        <input
                                                            type="text"
                                                            class="catalog-table-filter-input"
                                                            placeholder=t_string!(i18n, table_controls.filter)
                                                            prop:value=move || filter_input.get()
                                                            on:input=move |e| {
                                                                set_filter_input.set(event_target_value(&e));
                                                            }
                                                            on:blur=move |_| commit()
                                                            on:keydown=move |e: KeyboardEvent| {
                                                                if e.key() == "Enter" {
                                                                    commit();
                                                                }
                                                            }
                                                        />
                                                        {match (exact_filter, on_exact_change) {
                                                            (Some(exact_filter), Some(on_exact_change)) => view! {
                                                                <button
                                                                    type="button"
                                                                    class=move || if exact_filter.get() {
                                                                        "catalog-table-exact-toggle catalog-table-exact-toggle--active"
                                                                    } else {
                                                                        "catalog-table-exact-toggle"
                                                                    }
                                                                    aria-pressed=move || if exact_filter.get() { "true" } else { "false" }
                                                                    on:click=move |_| {
                                                                        on_exact_change.run(!exact_filter.get());
                                                                    }
                                                                >
                                                                    {exact_label}
                                                                </button>
                                                            }.into_any(),
                                                            _ => ().into_any(),
                                                        }}
                                                    </div>
                                                </th>
                                            }.into_any()
                                        } else {
                                            view! { <th class="catalog-table-filter-cell" scope="col"></th> }.into_any()
                                        }
                                    }).collect::<Vec<_>>()}
                                </tr>
                            }.into_any()
                        } else {
                            ().into_any()
                        }}
                    </thead>
                    <tbody>
                        {data.rows.iter().enumerate().map(|(idx, row)| {
                            view! {
                                <tr>
                                    {columns.iter().enumerate().map(|(column_idx, col)| {
                                        let value = row.get(col).unwrap_or(&Value::Null);
                                        let missing = is_missing_value(value);
                                        let formatted_value = format_display_cell_value(col, value);
                                        let reference_link = is_reference_column(col)
                                            .then(|| value.as_str().and_then(parse_reference_link))
                                            .flatten();
                                        let link_href = cell_link_href(col, value, &column_links, locale);
                                        let group = groups.get(col);
                                        let is_numeric = is_numeric_column(col, &column_metadata);
                                        let is_sticky = column_idx == 0;
                                        let mut cell_class = String::from("catalog-table-cell");
                                        if is_numeric {
                                            cell_class.push_str(" catalog-table-cell--numeric");
                                        }
                                        if is_sticky {
                                            cell_class.push_str(" catalog-table-sticky-col");
                                        }

                                        if let Some(link) = reference_link {
                                            let title = link.href.clone();
                                            view! {
                                                <td class=cell_class>
                                                    <a
                                                        class="catalog-table-ref-link"
                                                        href=link.href
                                                        target="_blank"
                                                        rel="noopener noreferrer"
                                                        title=title
                                                    >
                                                        {link.label}
                                                    </a>
                                                </td>
                                            }.into_any()
                                        } else if let Some(href) = link_href {
                                            view! {
                                                <td class=cell_class>
                                                    <A
                                                        href=href
                                                        attr:class="catalog-table-link"
                                                    >
                                                        {formatted_value}
                                                    </A>
                                                </td>
                                            }.into_any()
                                        } else if let Some(group) = group {
                                            let base_value = row.get(&group.base).unwrap_or(&Value::Null);
                                            let err1_value = group.err1.as_ref().and_then(|c| row.get(c));
                                            let err2_value = group.err2.as_ref().and_then(|c| row.get(c));
                                            let lim_value = group.lim.as_ref().and_then(|c| row.get(c));
                                            let err1 = err1_value.and_then(format_error_value);
                                            let err2 = err2_value.and_then(format_error_value);
                                            let lim_present = lim_value.map(is_value_present).unwrap_or(false);
                                            let base_formatted = format_cell_value(base_value);

                                            view! {
                                                <MeasurementCell
                                                    value=base_formatted
                                                    err1=err1
                                                    err2=err2
                                                    lim_present=lim_present
                                                    missing=is_missing_value(base_value)
                                                    sticky=is_sticky
                                                />
                                            }.into_any()
                                        } else {
                                            let full_method = if col == "discoverymethod" {
                                                value.as_str()
                                                    .filter(|method| discovery_method_abbreviation(method).is_some())
                                                    .map(str::to_owned)
                                            } else {
                                                None
                                            };
                                            let tooltip_id = format!("catalog-method-{idx}-tooltip");
                                            let tooltip_describedby = tooltip_id.clone();
                                            view! {
                                                <td class=cell_class>
                                                    {match full_method {
                                                        Some(full_method) => view! {
                                                            <span class="catalog-table-abbreviation" tabindex="0" aria-describedby=tooltip_describedby>
                                                                {formatted_value}
                                                                <span id=tooltip_id role="tooltip" class="catalog-table-tooltip">{full_method}</span>
                                                            </span>
                                                        }.into_any(),
                                                        None if missing => view! { <MissingValue/> }.into_any(),
                                                        None => formatted_value.into_any(),
                                                    }}
                                                </td>
                                            }.into_any()
                                        }
                                    }).collect::<Vec<_>>()}
                                </tr>
                            }
                        }).collect::<Vec<_>>()}
                    </tbody>
                </table>
            </div>

            {if data.rows.is_empty() {
                view! {
                    <div class="catalog-table-empty">
                        <div class="text-4xl mb-4">"🌌"</div>
                        <p class="text-lg">{t!(i18n, table_controls.no_data)}</p>
                    </div>
                }.into_any()
            } else {
                view! { <div></div> }.into_any()
            }}
        </div>
    }
}

/// Build query string for table pagination and sorting
///
/// # Arguments
/// * `page` - Current page number
/// * `sort_col` - Optional column name to sort by
/// * `order` - Sort order ("asc" or "desc")
///
/// # Returns
/// Query string like "page=2&sort=hostname&order=asc"
pub fn build_table_query(query: &TableQueryState) -> String {
    let mut query_params = Vec::new();
    if query.page > 1 {
        query_params.push(format!("page={}", query.page));
    }
    if let Some(col) = query.sort_col.as_deref() {
        query_params.push(format!("sort={}", col));
        query_params.push(format!("order={}", query.sort_order));
    }
    if !query.columns.is_empty() {
        let encoded = encode_query_value(&query.columns.join(","));
        query_params.push(format!("columns={}", encoded));
    }
    let trimmed = query.filter.trim();
    if !trimmed.is_empty() {
        let encoded = encode_query_value(trimmed);
        query_params.push(format!("filter={}", encoded));
    }
    if query.exact {
        query_params.push("exact=1".to_string());
    }
    query_params.join("&")
}

/// Format column name for display
fn format_column_name(col: &str, exoplanet_locale: Option<Locale>) -> String {
    if let Some(locale) = exoplanet_locale {
        let label = match col {
            "pl_name" => Some(td_string!(locale, exoplanet_columns.pl_name)),
            "hostname" => Some(td_string!(locale, exoplanet_columns.hostname)),
            "discoverymethod" => {
                Some(td_string!(locale, exoplanet_columns.discoverymethod))
            }
            "disc_year" => Some(td_string!(locale, exoplanet_columns.disc_year)),
            "pl_orbper" => Some(td_string!(locale, exoplanet_columns.pl_orbper)),
            "pl_rade" => Some(td_string!(locale, exoplanet_columns.pl_rade)),
            "pl_bmasse" => Some(td_string!(locale, exoplanet_columns.pl_bmasse)),
            "rowupdate" => Some(td_string!(locale, exoplanet_columns.rowupdate)),
            _ => None,
        };
        if let Some(label) = label {
            return label.to_string();
        }
    }

    match col {
        "hostname" => "Star Name".to_string(),
        "sy_dist" => "Distance (pc)".to_string(),
        "st_teff" => "Temperature (K)".to_string(),
        "st_mass" => "Mass (M☉)".to_string(),
        "sy_pnum" => "Planets".to_string(),
        "rowupdate" => "Updated".to_string(),
        _ => col.to_string(),
    }
}

fn default_exoplanet_description(
    col: &str,
    locale: Locale,
) -> Option<&'static str> {
    match col {
        "pl_name" => {
            Some(td_string!(locale, exoplanet_column_descriptions.pl_name))
        }
        "hostname" => {
            Some(td_string!(locale, exoplanet_column_descriptions.hostname))
        }
        "discoverymethod" => Some(td_string!(
            locale,
            exoplanet_column_descriptions.discoverymethod
        )),
        "disc_year" => {
            Some(td_string!(locale, exoplanet_column_descriptions.disc_year))
        }
        "pl_orbper" => {
            Some(td_string!(locale, exoplanet_column_descriptions.pl_orbper))
        }
        "pl_rade" => {
            Some(td_string!(locale, exoplanet_column_descriptions.pl_rade))
        }
        "pl_bmasse" => {
            Some(td_string!(locale, exoplanet_column_descriptions.pl_bmasse))
        }
        "rowupdate" => {
            Some(td_string!(locale, exoplanet_column_descriptions.rowupdate))
        }
        _ => None,
    }
}

fn build_column_title(
    description: Option<String>,
    unit: Option<String>,
) -> Option<String> {
    match (description, unit) {
        (Some(desc), Some(unit)) => Some(format!("{} [{}]", desc, unit)),
        (Some(desc), None) => Some(desc),
        (None, Some(unit)) => Some(format!("[{}]", unit)),
        (None, None) => None,
    }
}

fn is_missing_value(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(s) => s.trim().is_empty(),
        _ => false,
    }
}

fn is_value_present(value: &Value) -> bool {
    !is_missing_value(value)
}

fn is_numeric_datatype(datatype: &str) -> bool {
    matches!(
        datatype.trim().to_ascii_lowercase().as_str(),
        "double" | "float" | "real" | "int" | "integer" | "long" | "short"
    )
}

fn is_numeric_column(
    column: &str,
    metadata: &HashMap<String, ColumnMetadata>,
) -> bool {
    metadata
        .get(column)
        .is_some_and(|meta| is_numeric_datatype(&meta.datatype))
}

fn header_unit_label(display: &str, unit: Option<&str>) -> Option<String> {
    let unit = unit?.trim();
    if unit.is_empty() {
        return None;
    }
    let display = display.trim();
    if display.contains('(') || display.contains('[') {
        return None;
    }
    Some(unit.to_string())
}

fn encode_query_value(value: &str) -> String {
    value
        .replace('%', "%25")
        .replace(' ', "%20")
        .replace('#', "%23")
        .replace('&', "%26")
        .replace('?', "%3F")
}

fn cell_link_href(
    column: &str,
    value: &Value,
    column_links: &HashMap<String, String>,
    locale: Locale,
) -> Option<String> {
    let base = column_links.get(column)?;
    let name = value.as_str().filter(|name| !name.trim().is_empty())?;
    Some(format!(
        "{}{}",
        localized_path(base, locale),
        encode_path_segment(name)
    ))
}

fn format_error_value(value: &Value) -> Option<String> {
    if is_missing_value(value) {
        return None;
    }
    let formatted = format_cell_value(value);
    let trimmed = formatted
        .trim_start_matches('-')
        .trim_start_matches('+')
        .to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

/// Format cell value for display
fn format_display_cell_value(column: &str, value: &Value) -> String {
    if column == "discoverymethod"
        && let Some(abbreviation) =
            value.as_str().and_then(discovery_method_abbreviation)
    {
        return abbreviation.to_string();
    }
    format_cell_value(value)
}

fn discovery_method_abbreviation(method: &str) -> Option<&'static str> {
    match method {
        "Radial Velocity" => Some("RV"),
        "Transit Timing Variations" => Some("TTV"),
        "Eclipse Timing Variations" => Some("ETV"),
        "Pulsation Timing Variations" => Some("PTV"),
        "Orbital Brightness Modulation" => Some("OBM"),
        "Disk Kinematics" => Some("DK"),
        _ => None,
    }
}

fn format_cell_value(value: &Value) -> String {
    if is_missing_value(value) {
        return MISSING_VALUE_MARKER.to_string();
    }
    match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                if f.fract() == 0.0 {
                    format!("{:.0}", f)
                } else {
                    format!("{:.2}", f)
                }
            } else if let Some(i) = n.as_i64() {
                i.to_string()
            } else {
                n.to_string()
            }
        }
        _ => value.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_detail_links_use_column_destinations_locale_and_encoded_names() {
        let links = HashMap::from([
            ("pl_name".to_string(), "/exoplanets/".to_string()),
            ("hostname".to_string(), "/stellarhosts/".to_string()),
        ]);
        let name = Value::String("Host A+B/#".to_string());
        for (locale, prefix) in [
            (Locale::en, ""),
            (Locale::zh_CN, "/zh-CN"),
            (Locale::ja, "/ja"),
        ] {
            for (column, route) in
                [("pl_name", "exoplanets"), ("hostname", "stellarhosts")]
            {
                assert_eq!(
                    cell_link_href(column, &name, &links, locale),
                    Some(format!("{prefix}/{route}/Host%20A%2BB%2F%23"))
                );
            }
        }
        assert_eq!(name.as_str(), Some("Host A+B/#"));
        for value in [
            Value::Null,
            Value::String(String::new()),
            Value::String("  ".to_string()),
        ] {
            assert_eq!(
                cell_link_href("hostname", &value, &links, Locale::en),
                None
            );
        }
        assert_eq!(cell_link_href("other", &name, &links, Locale::en), None);
    }

    #[test]
    fn discovery_method_abbreviation_is_display_only() {
        for (method, abbreviation) in [
            ("Radial Velocity", "RV"),
            ("Transit Timing Variations", "TTV"),
            ("Eclipse Timing Variations", "ETV"),
            ("Pulsation Timing Variations", "PTV"),
            ("Orbital Brightness Modulation", "OBM"),
            ("Disk Kinematics", "DK"),
        ] {
            let value = Value::String(method.to_string());
            assert_eq!(
                format_display_cell_value("discoverymethod", &value),
                abbreviation
            );
            assert_eq!(format_display_cell_value("other_column", &value), method);
            assert_eq!(value.as_str(), Some(method));
            assert_eq!(discovery_method_abbreviation(method), Some(abbreviation));
        }
        for method in [
            "Transit",
            "Imaging",
            "Microlensing",
            "Astrometry",
            "Pulsar Timing",
            "Unknown method",
        ] {
            assert_eq!(discovery_method_abbreviation(method), None);
            assert_eq!(
                format_display_cell_value(
                    "discoverymethod",
                    &Value::String(method.to_string())
                ),
                method
            );
        }
        assert_eq!(
            format_display_cell_value("discoverymethod", &Value::Null),
            "—"
        );
    }

    #[test]
    fn default_exoplanet_tooltips_work_without_source_descriptions() {
        for locale in [Locale::en, Locale::zh_CN, Locale::ja] {
            for column in [
                "pl_name",
                "hostname",
                "discoverymethod",
                "disc_year",
                "pl_orbper",
                "pl_rade",
                "pl_bmasse",
                "rowupdate",
            ] {
                let description = default_exoplanet_description(column, locale)
                    .expect("default column description");
                assert!(!description.trim().is_empty());
                assert!(
                    build_column_title(Some(description.to_string()), None)
                        .is_some()
                );
            }
            let mass =
                default_exoplanet_description("pl_bmasse", locale).unwrap();
            assert!(mass.contains("M sin i"));
            assert!(mass.contains("pl_bmassprov"));
        }
        assert!(default_exoplanet_description("pl_eqt", Locale::en).is_none());
    }

    #[test]
    fn default_tooltips_retain_metadata_units() {
        let description =
            default_exoplanet_description("pl_rade", Locale::en).unwrap();
        let title = build_column_title(
            Some(description.to_string()),
            Some("Rearth".to_string()),
        )
        .unwrap();
        assert!(title.contains(description));
        assert!(title.ends_with("[Rearth]"));
    }

    #[test]
    fn default_exoplanet_headings_use_the_selected_locale() {
        assert_eq!(
            format_column_name("discoverymethod", Some(Locale::en)),
            "Disc. method"
        );
        for column in [
            "pl_name",
            "hostname",
            "discoverymethod",
            "disc_year",
            "pl_orbper",
            "pl_rade",
            "pl_bmasse",
            "rowupdate",
        ] {
            let english = format_column_name(column, Some(Locale::en));
            assert_ne!(english, column);
            for locale in [Locale::zh_CN, Locale::ja] {
                let translated = format_column_name(column, Some(locale));
                assert!(!translated.is_empty());
                assert_ne!(translated, column);
                assert_ne!(translated, english);
            }
        }
        assert_eq!(
            format_column_name("pl_name", Some(Locale::en)),
            "Planet name"
        );
        assert_eq!(
            format_column_name("pl_name", Some(Locale::zh_CN)),
            "行星名称"
        );
        assert_eq!(format_column_name("pl_name", Some(Locale::ja)), "惑星名");
        for (locale, heading) in [
            (Locale::en, "Mass"),
            (Locale::zh_CN, "质量"),
            (Locale::ja, "質量"),
        ] {
            assert_eq!(format_column_name("pl_bmasse", Some(locale)), heading);
        }
    }

    #[test]
    fn other_headings_preserve_scientific_keys_and_existing_aliases() {
        for locale in [Locale::en, Locale::zh_CN, Locale::ja] {
            assert_eq!(format_column_name("pl_eqt", Some(locale)), "pl_eqt");
            assert_eq!(
                format_column_name("future_column", Some(locale)),
                "future_column"
            );
            assert_eq!(
                format_column_name("sy_dist", Some(locale)),
                "Distance (pc)"
            );
        }
        assert_eq!(format_column_name("pl_name", None), "pl_name");
        assert_eq!(format_column_name("hostname", None), "Star Name");
    }

    fn metadata(datatype: &str, unit: Option<&str>) -> ColumnMetadata {
        ColumnMetadata {
            name: "column".to_string(),
            description: None,
            unit: unit.map(str::to_string),
            datatype: datatype.to_string(),
        }
    }

    #[test]
    fn numeric_columns_follow_metadata_datatypes() {
        let metadata_map = HashMap::from([
            ("pl_rade".to_string(), metadata("Double", Some("Rearth"))),
            ("disc_year".to_string(), metadata("Int", None)),
            ("st_mass".to_string(), metadata(" int ", None)),
            ("hostname".to_string(), metadata("CharASCII", None)),
        ]);

        assert!(is_numeric_column("pl_rade", &metadata_map));
        assert!(is_numeric_column("disc_year", &metadata_map));
        assert!(is_numeric_column("st_mass", &metadata_map));
        assert!(!is_numeric_column("hostname", &metadata_map));
        assert!(!is_numeric_column("pl_name", &metadata_map));
        for numeric in ["Double", "Int", "Float", "Integer", "real"] {
            assert!(is_numeric_datatype(numeric));
        }
        for text in ["CharASCII", "String", "Date", ""] {
            assert!(!is_numeric_datatype(text));
        }
    }

    #[test]
    fn missing_values_share_one_marked_value() {
        for missing in [
            Value::Null,
            Value::String(String::new()),
            Value::String("   ".to_string()),
        ] {
            assert!(is_missing_value(&missing));
            assert!(!is_value_present(&missing));
            assert_eq!(format_cell_value(&missing), MISSING_VALUE_MARKER);
            assert_eq!(format_error_value(&missing), None);
        }
        assert_eq!(MISSING_VALUE_LABEL, "no value");
        for present in [
            Value::String("Kepler-10 b".to_string()),
            Value::from(12.5),
            Value::from(0),
        ] {
            assert!(!is_missing_value(&present));
            assert_ne!(format_cell_value(&present), MISSING_VALUE_MARKER);
        }
        assert_eq!(format_cell_value(&Value::from(12)), "12");
        assert_eq!(format_cell_value(&Value::from(12.5)), "12.50");
    }

    #[test]
    fn header_units_are_shown_once() {
        assert_eq!(
            header_unit_label("Planet radius", Some("Rearth")),
            Some("Rearth".to_string())
        );
        assert_eq!(
            header_unit_label("Mass", Some("  Mearth  ")),
            Some("Mearth".to_string())
        );
        assert_eq!(header_unit_label("Mass", Some("  ")), None);
        assert_eq!(header_unit_label("Mass", None), None);
        assert_eq!(header_unit_label("Distance (pc)", Some("pc")), None);
        assert_eq!(header_unit_label("Mass (M☉)", Some("Msun")), None);
        assert_eq!(header_unit_label("Coordinate [deg]", Some("deg")), None);
    }
}
