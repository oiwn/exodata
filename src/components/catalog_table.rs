use crate::i18n::*;
use crate::locale::localized_path;
use crate::structured_data::{StructuredData, collection_page_schema};
use crate::table::browser;
use crate::table::view_export::{
    CSV_MIME_TYPE, JSON_MIME_TYPE, export_csv, export_json,
};
use crate::table::{
    PaginationLinks, Table, TablePaginationState, TableQuerySignals,
    build_column_model,
};
use crate::{
    error_template::{AppError, ErrorTemplate},
    server::functions::TableData,
};
use exo_types::metadata::ColumnMetadata;
use leptos::error::Errors;
use leptos::prelude::*;
use leptos::serde_json::Value;
use leptos_meta::{Link, Meta, Title};
use leptos_router::components::A;
use std::collections::HashMap;
use std::time::Duration;

#[component]
pub fn CatalogTableMeta(
    title: String,
    description: String,
    canonical_path: &'static str,
    collection_name: &'static str,
) -> impl IntoView {
    let canonical_url = crate::metadata_helpers::canonical_url(canonical_path);
    let structured_description = description.clone();

    view! {
        <Title text=title/>
        <Meta name="description" content=description/>
        <Link rel="canonical" href=canonical_url/>
        <StructuredData
            value=collection_page_schema(
                collection_name,
                &structured_description,
                canonical_path,
            )
        />
    }
}

#[component]
pub fn CatalogTablePageShell(children: Children) -> impl IntoView {
    view! {
        <div class="catalog-table-page">
            <div class="catalog-table-page__container">{children()}</div>
        </div>
    }
}

#[component]
pub fn CatalogTablePageHeader(
    icon: &'static str,
    title: &'static str,
    subtitle: &'static str,
) -> impl IntoView {
    let i18n = use_i18n();
    let overview_href = localized_path("/", i18n.get_locale_untracked());
    view! {
        <div class="catalog-table-page__header">
            <A href=overview_href attr:class="catalog-table-page__back-link">
                <span>"←"</span>
                <span>{t!(i18n, table_controls.back_to_overview)}</span>
            </A>

            <h1 class="catalog-table-page__title">
                {icon} " " {title}
            </h1>
            <p class="catalog-table-page__subtitle">{subtitle}</p>
        </div>
    }
}

#[component]
pub fn CatalogTableLoadingFallback() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="catalog-table-loading">
            <div class="catalog-table-loading__spinner">
                <div class="catalog-table-loading__ring"></div>
                <div class="catalog-table-loading__icon">"🪐"</div>
            </div>
            <span class="catalog-table-loading__label">{t!(i18n, table_controls.loading)}</span>
        </div>
    }
}

#[component]
pub fn CatalogTableErrorState(error_msg: String) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="catalog-table-error">
            <div class="catalog-table-error__body">
                <span class="catalog-table-error__icon">"⚠️"</span>
                <div>
                    <h3 class="catalog-table-error__title">{t!(i18n, table_controls.connection_error)}</h3>
                    <p class="catalog-table-error__message">{error_msg}</p>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn CatalogTablePaginationControls(
    state: TablePaginationState,
    on_prev: Callback<()>,
    on_next: Callback<()>,
    #[prop(optional)] page_links: Option<AnyView>,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="catalog-table-pagination">
            <div class="catalog-table-pagination__summary">
                {t!(i18n, table_controls.records_summary, start = state.start, end = state.end, total = state.total)}
            </div>

            {page_links}

            <div class="catalog-table-pagination__actions">
                <button
                    class="catalog-table-pagination__button"
                    disabled=!state.can_go_prev
                    on:click=move |_| on_prev.run(())
                >
                    {t!(i18n, table_controls.previous)}
                </button>

                <div class="catalog-table-pagination__status">
                    {t!(i18n, table_controls.page_summary, page = state.current_page, total = state.total_pages)}
                </div>

                <button
                    class="catalog-table-pagination__button"
                    disabled=!state.can_go_next
                    on:click=move |_| on_next.run(())
                >
                    {t!(i18n, table_controls.next)}
                </button>
            </div>
        </div>
    }
}

#[component]
pub fn CatalogTableActions(
    rows: Vec<Value>,
    columns: Vec<String>,
    page: usize,
    collection: &'static str,
) -> impl IntoView {
    let i18n = use_i18n();
    let (copied, set_copied) = signal(false);

    let csv_columns = columns.clone();
    let csv_rows = rows.clone();
    let on_csv = move |_| {
        let content = export_csv(&csv_columns, &csv_rows);
        let filename = format!("{collection}-page-{page}.csv");
        browser::download_file(&filename, CSV_MIME_TYPE, &content);
    };

    let json_columns = columns;
    let json_rows = rows;
    let on_json = move |_| {
        let Ok(content) = export_json(&json_columns, &json_rows) else {
            return;
        };
        let filename = format!("{collection}-page-{page}.json");
        browser::download_file(&filename, JSON_MIME_TYPE, &content);
    };

    let on_copy = move |_| {
        let url = browser::current_url();
        if url.is_empty() || !browser::copy_text(&url) {
            return;
        }
        set_copied.set(true);
        set_timeout(move || set_copied.set(false), Duration::from_millis(1800));
    };

    view! {
        <div
            class="catalog-table-actions"
            role="group"
            aria-label=t_string!(i18n, table_controls.export_actions)
        >
            <button
                type="button"
                class="catalog-table-action-button"
                title=t_string!(i18n, table_controls.export_csv_title)
                on:click=on_csv
            >
                {t!(i18n, table_controls.export_csv)}
            </button>
            <button
                type="button"
                class="catalog-table-action-button"
                title=t_string!(i18n, table_controls.export_json_title)
                on:click=on_json
            >
                {t!(i18n, table_controls.export_json)}
            </button>
            <button
                type="button"
                class=move || if copied.get() {
                    "catalog-table-action-button catalog-table-action-button--copied"
                } else {
                    "catalog-table-action-button"
                }
                title=t_string!(i18n, table_controls.copy_link_title)
                aria-live="polite"
                on:click=on_copy
            >
                {move || if copied.get() {
                    t_string!(i18n, table_controls.copied)
                } else {
                    t_string!(i18n, table_controls.copy_link)
                }}
            </button>
        </div>
    }
}

#[component]
pub fn CatalogTableResult(
    data: TableData,
    table_state: TableQuerySignals,
    available_columns: HashMap<String, ColumnMetadata>,
    total_pages: usize,
    can_go_prev: bool,
    can_go_next: bool,
    on_sort: Callback<String>,
    on_filter_commit: Callback<String>,
    on_exact_change: Callback<bool>,
    on_prev_page: Callback<()>,
    on_next_page: Callback<()>,
    on_page_change: Callback<usize>,
    base_path: &'static str,
    link_column: &'static str,
    link_base: &'static str,
    #[prop(optional)] additional_links: Vec<(&'static str, &'static str)>,
) -> AnyView {
    if catalog_page_is_out_of_range(&data) {
        return catalog_not_found_view();
    }

    let total = data.total;
    let page = data.page;
    let limit = data.limit;
    let start = (page - 1) * limit + 1;
    let end = std::cmp::min(page * limit, total);
    let pagination_state = TablePaginationState::new(
        start,
        end,
        total,
        table_state.current_page.get(),
        total_pages,
        can_go_prev,
        can_go_next,
    );
    let all_columns: Vec<String> = available_columns.keys().cloned().collect();
    let exoplanet_headings =
        crate::locale::strip_locale_prefix(base_path) == "/exoplanets";
    let model =
        build_column_model(&all_columns, &table_state.selected_columns.get());
    let export_columns = model.display_columns.clone();
    let export_rows = data.rows.clone();
    let export_page = data.page;
    let export_collection = base_path.trim_start_matches('/');
    let mut column_links =
        HashMap::from([(link_column.to_string(), link_base.to_string())]);
    column_links.extend(
        additional_links
            .into_iter()
            .map(|(column, base)| (column.to_string(), base.to_string())),
    );

    view! {
        <div class="space-y-6">
            <div class="catalog-table-toolbar">
                <CatalogTablePaginationControls
                    state=pagination_state
                    on_prev=on_prev_page
                    on_next=on_next_page
                />

                <CatalogTableActions
                    rows=export_rows
                    columns=export_columns
                    page=export_page
                    collection=export_collection
                />
            </div>

            <Table
                data=data
                on_sort=on_sort
                current_sort_column=table_state.sort_column.get()
                current_sort_order=table_state.sort_order.get()
                column_metadata=available_columns
                exoplanet_headings=exoplanet_headings
                display_columns=model.display_columns
                column_groups=model.groups
                filter_input=table_state.filter_input
                set_filter_input=table_state.set_filter_input
                on_filter_commit=on_filter_commit
                exact_filter=table_state.exact_filter
                on_exact_change=on_exact_change
                column_links=column_links
            />

            <CatalogTablePaginationControls
                state=pagination_state
                on_prev=on_prev_page
                on_next=on_next_page
                page_links=pagination_links_view(
                    localized_path(base_path, use_i18n().get_locale_untracked()),
                    pagination_state,
                    table_state.sort_column.get(),
                    table_state.sort_order.get(),
                    table_state.selected_columns.get(),
                    table_state.filter_text.get(),
                    table_state.exact_filter.get(),
                    on_page_change,
                )
            />
        </div>
    }
    .into_any()
}

#[allow(clippy::too_many_arguments)]
pub fn pagination_links_view(
    base_url: String,
    pagination_state: TablePaginationState,
    sort_col: Option<String>,
    sort_order: String,
    columns: Vec<String>,
    filter: String,
    exact: bool,
    on_page_change: Callback<usize>,
) -> AnyView {
    view! {
        <PaginationLinks
            current_page=pagination_state.current_page
            total_pages=pagination_state.total_pages
            base_url=base_url
            sort_col=sort_col
            sort_order=sort_order
            columns=columns
            filter=filter
            exact=exact
            on_page_change=on_page_change
        />
    }
    .into_any()
}

pub fn catalog_not_found_view() -> AnyView {
    let mut errors = Errors::default();
    errors.insert_with_default_key(AppError::NotFound);
    view! { <ErrorTemplate outside_errors=errors/> }.into_any()
}

pub fn catalog_page_is_out_of_range(data: &TableData) -> bool {
    !crate::table::is_table_page_in_range(data.page, data.total, data.limit)
}
