use crate::components::catalog_table::{
    CatalogTableErrorState, CatalogTableLoadingFallback, CatalogTableMeta,
    CatalogTablePageHeader, CatalogTablePageShell, CatalogTableResult,
    catalog_not_found_view,
};
use crate::components::column_selector::{ColumnPreset, ColumnSelector};
use crate::components::loading_overlay::LoadingOverlay;
use crate::i18n::*;
use crate::locale::localized_path;
use crate::metadata::use_app_metadata_store;
use crate::server::functions::get_exoplanets_page;
use crate::table::{
    TableQuerySignals, TableQueryState, build_column_model,
    initialize_table_query, navigate_table_query,
};
use leptos::prelude::*;
use leptos_router::LazyRoute;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_navigate, use_query_map};
use leptos_router::lazy_route;

const EXOPLANETS_BASE_PATH: &str = "/exoplanets";
pub const DEFAULT_EXOPLANETS_COLUMNS: [&str; 8] = [
    "pl_name",
    "hostname",
    "discoverymethod",
    "disc_year",
    "pl_orbper",
    "pl_rade",
    "pl_bmasse",
    "rowupdate",
];
const EXOPLANET_PRESET_DISCOVERY_COLUMNS: [&str; 7] = [
    "pl_name",
    "hostname",
    "discoverymethod",
    "disc_year",
    "disc_facility",
    "disc_telescope",
    "disc_refname",
];
const EXOPLANET_PRESET_ORBIT_COLUMNS: [&str; 8] = [
    "pl_name",
    "hostname",
    "pl_orbper",
    "pl_orbsmax",
    "pl_orbeccen",
    "pl_orbincl",
    "pl_orblper",
    "pl_tranmid",
];
const EXOPLANET_PRESET_PHYSICAL_COLUMNS: [&str; 9] = [
    "pl_name",
    "hostname",
    "pl_rade",
    "pl_bmasse",
    "pl_dens",
    "pl_eqt",
    "pl_insol",
    "st_teff",
    "st_mass",
];

fn navigate_exoplanets(
    navigate: &impl Fn(&str, NavigateOptions),
    query: &TableQueryState,
    options: NavigateOptions,
    locale: Locale,
) {
    let base_path = localized_path(EXOPLANETS_BASE_PATH, locale);
    navigate_table_query(navigate, &base_path, query, options);
}

#[derive(Clone)]
pub struct ExoplanetsTableLazy;

#[lazy_route]
impl LazyRoute for ExoplanetsTableLazy {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! { <ExoplanetsTablePage/> }.into_any()
    }
}

#[component]
pub fn ExoplanetsTablePage() -> impl IntoView {
    let i18n = use_i18n();
    let query_map = use_query_map();
    let navigate = use_navigate();

    let initial = query_map.with_untracked(|q| {
        initialize_table_query(
            q.get("page").as_deref(),
            q.get("sort").as_deref(),
            q.get("order").as_deref(),
            q.get("columns").as_deref(),
            q.get("filter").as_deref(),
            q.get("exact").as_deref(),
            &DEFAULT_EXOPLANETS_COLUMNS,
        )
    });
    let mut initial = match initial {
        Ok(initial) => initial,
        Err(_) => return catalog_not_found_view(),
    };
    initial.state = initial.state.with_exoplanets_default_sort();
    initial.canonical_query = initial
        .canonical_query
        .map(|query| query.with_exoplanets_default_sort());
    let canonical_query = initial.canonical_query.clone();

    if let Some(canonical_query) = canonical_query.clone() {
        let navigate = navigate.clone();
        Effect::new(move |_| {
            navigate_exoplanets(
                &navigate,
                &canonical_query,
                NavigateOptions {
                    replace: true,
                    scroll: false,
                    ..Default::default()
                },
                i18n.get_locale_untracked(),
            );
        });
    }

    let table_state = TableQuerySignals::new(
        initial.state.page,
        initial.state.sort_col,
        initial.state.sort_order,
        initial.state.columns,
        initial.state.filter,
        initial.state.exact,
    );
    Effect::new(move |_| {
        let query = query_map.with(|q| {
            initialize_table_query(
                q.get("page").as_deref(),
                q.get("sort").as_deref(),
                q.get("order").as_deref(),
                q.get("columns").as_deref(),
                q.get("filter").as_deref(),
                q.get("exact").as_deref(),
                &DEFAULT_EXOPLANETS_COLUMNS,
            )
        });
        if let Ok(query) = query {
            let query = query.state.with_exoplanets_default_sort();
            if untrack(|| table_state.query()) != query {
                table_state.set_filter_input.set(query.filter.clone());
                table_state.set_query(query);
            }
        }
    });
    let (selector_is_open, set_selector_is_open) = signal(false);
    let (is_loading, set_is_loading) = signal(false);
    let (has_loaded, set_has_loaded) = signal(false);

    let app_metadata = use_app_metadata_store();
    let available_columns =
        Signal::derive(move || app_metadata.with(|m| m.exoplanets.clone()));

    let fetch_columns = Signal::derive(move || {
        let all_columns: Vec<String> =
            available_columns.get().keys().cloned().collect();
        build_column_model(&all_columns, &table_state.selected_columns.get())
            .fetch_columns
    });

    let table_resource = Resource::new(
        move || {
            (
                table_state.current_page.get(),
                table_state.sort_column.get(),
                table_state.sort_order.get(),
                fetch_columns.get(),
                table_state.filter_text.get(),
                table_state.exact_filter.get(),
            )
        },
        move |(page, sort_col, order, columns, filter, exact)| async move {
            let columns_param = if columns.is_empty() {
                None
            } else {
                Some(columns.join(","))
            };
            let filter_param = if filter.trim().is_empty() {
                None
            } else {
                Some(filter)
            };
            get_exoplanets_page(
                page,
                50,
                sort_col,
                Some(order),
                columns_param,
                filter_param,
                exact,
            )
            .await
        },
    );

    Effect::new(move |prev: Option<TableQueryState>| {
        let current = table_state.query();
        if let Some(prev_val) = prev
            && prev_val != current
        {
            set_is_loading.set(true);
        }
        current
    });

    Effect::new(move |_| match table_resource.get() {
        Some(Ok(_)) => {
            set_is_loading.set(false);
            if !has_loaded.get() {
                set_has_loaded.set(true);
            }
        }
        Some(Err(_)) => set_is_loading.set(false),
        None => {}
    });

    let show_overlay =
        Signal::derive(move || is_loading.get() && has_loaded.get());

    let total_pages = move || {
        table_resource
            .get()
            .and_then(|res| res.ok())
            .map(|data| {
                if data.limit == 0 {
                    1
                } else {
                    data.total.div_ceil(data.limit)
                }
            })
            .unwrap_or(1)
    };

    let can_go_prev = move || table_state.current_page.get() > 1;
    let can_go_next = move || table_state.current_page.get() < total_pages();

    let on_sort = Callback::new({
        let navigate = navigate.clone();
        move |column: String| {
            let query = table_state.query().with_exoplanets_sort_column(column);
            table_state.set_query(query.clone());
            navigate_exoplanets(
                &navigate,
                &query,
                Default::default(),
                i18n.get_locale_untracked(),
            );
        }
    });

    let on_columns_change = Callback::new({
        let navigate = navigate.clone();
        move |columns: Vec<String>| {
            let query = table_state
                .query()
                .with_columns(columns)
                .with_exoplanets_default_sort();
            table_state.set_query(query.clone());
            navigate_exoplanets(
                &navigate,
                &query,
                NavigateOptions {
                    scroll: false,
                    ..Default::default()
                },
                i18n.get_locale_untracked(),
            );
        }
    });

    let on_filter_commit = Callback::new({
        let navigate = navigate.clone();
        move |value: String| {
            let query = table_state.query().with_filter(value);
            table_state.set_query(query.clone());
            navigate_exoplanets(
                &navigate,
                &query,
                NavigateOptions {
                    scroll: false,
                    ..Default::default()
                },
                i18n.get_locale_untracked(),
            );
        }
    });

    let on_exact_change = Callback::new({
        let navigate = navigate.clone();
        move |exact: bool| {
            let query = table_state.query().with_exact(exact);
            table_state.set_query(query.clone());
            navigate_exoplanets(
                &navigate,
                &query,
                NavigateOptions {
                    scroll: false,
                    ..Default::default()
                },
                i18n.get_locale_untracked(),
            );
        }
    });

    let on_page_change = Callback::new({
        let navigate = navigate.clone();
        move |page: usize| {
            let query = table_state.query().with_page(page);
            table_state.set_query(query.clone());
            navigate_exoplanets(
                &navigate,
                &query,
                Default::default(),
                i18n.get_locale_untracked(),
            );
        }
    });

    let on_prev_page = Callback::new({
        move |_| {
            if can_go_prev() {
                on_page_change.run(table_state.current_page.get() - 1);
            }
        }
    });

    let on_next_page = Callback::new({
        move |_| {
            if can_go_next() {
                on_page_change.run(table_state.current_page.get() + 1);
            }
        }
    });

    let column_presets = vec![
        ColumnPreset::new(
            t_string!(i18n, table_controls.preset_basic),
            &DEFAULT_EXOPLANETS_COLUMNS,
        ),
        ColumnPreset::new(
            t_string!(i18n, table_controls.preset_discovery),
            &EXOPLANET_PRESET_DISCOVERY_COLUMNS,
        ),
        ColumnPreset::new(
            t_string!(i18n, table_controls.preset_orbit),
            &EXOPLANET_PRESET_ORBIT_COLUMNS,
        ),
        ColumnPreset::new(
            t_string!(i18n, table_controls.preset_physical),
            &EXOPLANET_PRESET_PHYSICAL_COLUMNS,
        ),
    ];

    view! {
        <CatalogTableMeta
            title=crate::metadata_helpers::exoplanets_title()
            description=crate::metadata_helpers::exoplanets_description()
            canonical_path=EXOPLANETS_BASE_PATH
            collection_name="Exoplanets"
        />
        <CatalogTablePageShell>
            <CatalogTablePageHeader
                icon="🪐"
                title=t_string!(i18n, table_controls.exoplanets_title)
                subtitle=t_string!(i18n, table_controls.exoplanets_subtitle)
            />

            <ColumnSelector
                available_columns=available_columns
                selected_columns=table_state.selected_columns
                on_change=on_columns_change
                is_open=selector_is_open
                on_toggle=Callback::new(move |state| set_selector_is_open.set(state))
                presets=column_presets
            />

            <div class="catalog-table-page__content">
                {move || {
                    if table_state.sort_column.get().as_deref() == Some("rowupdate")
                        && !table_state.selected_columns.get().iter().any(|column| column == "rowupdate")
                    {
                        let order = if table_state.sort_order.get() == "desc" { t_string!(i18n, table_controls.newest_first) } else { t_string!(i18n, table_controls.oldest_first) };
                        view! { <p class="text-sm text-gray-300">{t!(i18n, table_controls.sorted_updated, order = order)}</p> }.into_any()
                    } else {
                        ().into_any()
                    }
                }}
                <LoadingOverlay loading=show_overlay />
                <Transition fallback=move || view! { <CatalogTableLoadingFallback/> }>
                    {move || {
                        table_resource.get().map(|result| match result {
                            Ok(data) => view! {
                                <CatalogTableResult
                                    data=data
                                    table_state=table_state
                                    available_columns=available_columns.get()
                                    total_pages=total_pages()
                                    can_go_prev=can_go_prev()
                                    can_go_next=can_go_next()
                                    on_sort=on_sort
                                    on_filter_commit=on_filter_commit
                                    on_exact_change=on_exact_change
                                    on_prev_page=on_prev_page
                                    on_next_page=on_next_page
                                    on_page_change=on_page_change
                                    base_path=EXOPLANETS_BASE_PATH
                                    link_column="pl_name"
                                    link_base="/exoplanets/"
                                    additional_links=vec![("hostname", "/stellarhosts/")]
                                />
                            }.into_any(),
                            Err(err) => view! {
                                <CatalogTableErrorState
                                    error_msg=format!("{} {}", t_string!(i18n, table_controls.error_loading), err)
                                />
                            }
                            .into_any(),
                        })
                    }}
                </Transition>
            </div>
        </CatalogTablePageShell>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn exoplanet_navigation_preserves_locale_and_scientific_query_keys() {
        let query = TableQueryState::new(
            2,
            Some("pl_rade".to_string()),
            "asc".to_string(),
            vec!["pl_name".to_string(), "pl_rade".to_string()],
            "Kepler".to_string(),
        );
        for (locale, prefix) in [
            (Locale::en, "/exoplanets?"),
            (Locale::zh_CN, "/zh-CN/exoplanets?"),
            (Locale::ja, "/ja/exoplanets?"),
        ] {
            let captured = RefCell::new(String::new());
            navigate_exoplanets(
                &|url, _| *captured.borrow_mut() = url.to_string(),
                &query,
                Default::default(),
                locale,
            );
            let url = captured.into_inner();
            assert!(url.starts_with(prefix));
            assert!(url.contains("page=2"));
            assert!(url.contains("sort=pl_rade"));
            assert!(url.contains("columns=pl_name,pl_rade"));
            assert!(url.contains("filter=Kepler"));
        }
    }
}
