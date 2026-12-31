#![recursion_limit = "256"]

#[cfg(feature = "ssr")]
fn main() {
    // SSR of the exoplanet detail page overflowed tokio's default 2 MiB
    // worker stack in the release build (v0.5.0 crash loop).
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .thread_stack_size(8 * 1024 * 1024)
        .enable_all()
        .build()
        .expect("failed to build tokio runtime")
        .block_on(start_server());
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // no client-side main function
    // unless we want this to work with e.g., Trunk for a purely client-side app
    // see lib.rs for hydration function instead
}

#[cfg(feature = "ssr")]
async fn start_server() {
    use axum::Router;
    use exo_core::metadata;
    use exo_core::tables::common as data_common;
    use exo_core::tables::overview as aggregation;
    use exodata_web::app::{App, shell};
    use exodata_web::metadata::AppMetadata;
    use exodata_web::server::data::{
        insights as server_insights, tables as server_tables,
    };
    use exodata_web::server::functions::{DataStats, compute_world_highlights};
    use exodata_web::server::{self, ApiState};
    use leptos::prelude::{get_configuration, provide_context};
    use leptos_axum::{LeptosRoutes, generate_route_list};
    use std::collections::HashMap;
    use std::path::Path;
    use std::sync::Arc;
    use std::time::Instant;

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let data_dir = std::env::var("EXO_DATA_DIR")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "data".to_string());
    let data_dir = Path::new(&data_dir);

    // Load dataframes at startup
    let stellarhosts_path = data_dir.join("stellarhosts.parquet");
    let stellarhosts_df = match data_common::load_parquet(
        &stellarhosts_path.to_string_lossy(),
        None,
    ) {
        Ok(df) => Arc::new(df),
        Err(e) => panic!("Failed to load stellarhosts data: {}", e),
    };

    let exoplanets_path = data_dir.join("exoplanets.parquet");
    let exoplanets_df =
        match data_common::load_parquet(&exoplanets_path.to_string_lossy(), None)
        {
            Ok(df) => Arc::new(df),
            Err(e) => panic!("Failed to load exoplanets data: {}", e),
        };

    // Load metadata from TOML files
    let stellarhosts_metadata = match metadata::load_metadata_toml(
        &data_dir.join("stellarhosts-metadata.toml"),
    ) {
        Ok(meta) => Arc::new(meta),
        Err(e) => panic!("Failed to load stellarhosts metadata: {}", e),
    };

    let exoplanets_metadata = match metadata::load_metadata_toml(
        &data_dir.join("exoplanets-metadata.toml"),
    ) {
        Ok(meta) => Arc::new(meta),
        Err(e) => panic!("Failed to load exoplanets metadata: {}", e),
    };
    let app_metadata = AppMetadata {
        stellarhosts: stellarhosts_metadata.as_ref().clone(),
        exoplanets: exoplanets_metadata.as_ref().clone(),
    };
    let metadata_json = leptos::serde_json::to_string(&app_metadata)
        .expect("Failed to serialize metadata for hydration");

    // Precompute overview stats for cache-backed access.
    let (stellarhosts_total, exoplanets_total) =
        aggregation::get_total_counts(&stellarhosts_df, &exoplanets_df);
    let avg_stellar_temp =
        aggregation::get_avg_temperature(&stellarhosts_df).unwrap_or(0.0);
    let avg_stellar_distance =
        aggregation::get_avg_distance(&stellarhosts_df).unwrap_or(0.0);
    let discovery_methods =
        aggregation::get_discovery_methods(&exoplanets_df, 10);
    let planet_size_categories =
        aggregation::get_planet_size_categories(&exoplanets_df);
    let planet_mass_bands = aggregation::get_planet_mass_bands(&exoplanets_df);
    let mut class_counts: HashMap<String, usize> =
        aggregation::get_stellar_classes(&stellarhosts_df, usize::MAX)
            .into_iter()
            .collect();
    let stellar_classes = ["O", "B", "A", "F", "G", "K", "M"]
        .into_iter()
        .map(|class| (class.to_string(), class_counts.remove(class).unwrap_or(0)))
        .collect();
    let planet_temperature_bands =
        aggregation::get_planet_temperature_bands(&exoplanets_df);
    let detection_sources = aggregation::get_detection_sources(&exoplanets_df, 7);
    let discovery_years =
        aggregation::get_discovery_year_counts(&exoplanets_df, 10);
    let orbital_period_buckets =
        aggregation::get_orbital_period_buckets(&exoplanets_df);
    let (data_updated, recent_planets) = catalog_update_activity(&exoplanets_df);
    let worlds = compute_world_highlights(&exoplanets_df, &stellarhosts_df);
    let overview_stats = Arc::new(DataStats {
        stellarhosts_total,
        exoplanets_total,
        avg_stellar_temp,
        avg_stellar_distance,
        discovery_methods,
        planet_size_categories,
        planet_mass_bands,
        stellar_classes,
        planet_temperature_bands,
        detection_sources,
        discovery_years,
        orbital_period_buckets,
        data_updated,
        recent_planets,
        worlds,
    });

    let highlights = Arc::new(
        exo_core::highlights::HighlightIndex::build(&exoplanets_df)
            .unwrap_or_else(|e| panic!("Failed to build highlight index: {e}")),
    );

    let table_cache = server::cache::build_table_cache(400);
    let host_detail_cache = server::cache::build_host_detail_cache(512);
    let insight_cache = server::cache::build_insight_cache(32);
    let content_dir = std::env::var("EXO_CONTENT_DIR")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "content/systems".to_string());
    let host_descriptions =
        Arc::new(server::data::descriptions::load_host_descriptions(
            Path::new(&content_dir),
        ));
    tracing::info!(
        "Loaded {} stellar-host descriptions from {}",
        host_descriptions.len(),
        content_dir
    );
    let news_dir = std::env::var("EXO_NEWS_DIR")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "content/news".to_string());
    let news = Arc::new(server::data::news::load_news(Path::new(&news_dir)));
    tracing::info!("Loaded {} news articles from {}", news.len(), news_dir);
    let site_url = Arc::new(
        std::env::var("SITE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "https://exodata.space".to_string()),
    );
    let sitemaps = Arc::new(
        server::handlers::build_sitemaps(
            site_url.as_str(),
            &stellarhosts_df,
            &exoplanets_df,
            &news,
        )
        .unwrap_or_else(|e| panic!("Failed to build sitemaps: {}", e)),
    );
    let atom_feed_xml =
        Arc::new(server::handlers::build_atom_feed(site_url.as_str(), &news));

    let api_state = ApiState {
        site_url,
        sitemap_index_xml: Arc::new(sitemaps.index.clone()),
        sitemap_static_xml: Arc::new(sitemaps.static_pages.clone()),
        sitemap_entity_xml: Arc::new(
            sitemaps
                .entity_sitemaps
                .iter()
                .map(|(filename, xml)| (filename.clone(), Arc::new(xml.clone())))
                .collect(),
        ),
        atom_feed_xml,
        stellarhosts_df,
        exoplanets_df,
        stellarhosts_metadata,
        exoplanets_metadata,
        overview_stats,
        highlights,
        table_cache,
        host_detail_cache,
        insight_cache,
        host_descriptions,
        news,
    };

    // Prewarm default table cache entries before serving any requests.
    let prewarm_started = Instant::now();
    server_tables::prewarm_default_pages(&api_state)
        .await
        .unwrap_or_else(|e| panic!("Startup prewarm failed for {e}"));
    tracing::info!(
        "table cache prewarm complete in {:?}",
        prewarm_started.elapsed()
    );

    let insight_prewarm_started = Instant::now();
    for def in exo_core::insights::INSIGHTS {
        server_insights::get_insight_cached(
            &api_state.stellarhosts_df,
            &api_state.exoplanets_df,
            &api_state.insight_cache,
            def.meta.slug,
        )
        .await
        .unwrap_or_else(|e| {
            panic!(
                "Startup prewarm failed for insight {}: {}",
                def.meta.slug, e
            )
        });
    }
    tracing::info!(
        "insight cache prewarm complete in {:?}",
        insight_prewarm_started.elapsed()
    );

    let ga_measurement_id = std::env::var("LEPTOS_GA_ID").ok();

    // Local dev: use Cargo.toml (via cargo-leptos)
    // Production: use LEPTOS_* environment variables
    // See: https://github.com/leptos-rs/start-axum#executing-a-server-on-a-remote-machine-without-the-toolchain
    let conf = if std::path::Path::new("Cargo.toml").exists() {
        get_configuration(Some("Cargo.toml"))
    } else {
        get_configuration(None)
    }
    .expect("Failed to load Leptos configuration");
    let leptos_options = conf.leptos_options;
    let addr = leptos_options.site_addr;
    let hash_files = leptos_options.hash_files;
    let routes = generate_route_list(App);

    // Create a shared context provider closure for both SSR and server functions
    let provide_api_state = {
        let api_state = api_state.clone();
        let app_metadata = app_metadata.clone();
        move || {
            provide_context(api_state.clone());
            provide_context(app_metadata.clone());
        }
    };

    // Build Leptos app first
    let app: Router = Router::new()
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            provide_api_state.clone(),
            {
                let leptos_options = leptos_options.clone();
                let ga_measurement_id = ga_measurement_id.clone();
                let metadata_json = metadata_json.clone();
                move || {
                    shell(
                        leptos_options.clone(),
                        ga_measurement_id.clone(),
                        metadata_json.clone(),
                    )
                }
            },
        )
        .route_service(
            &leptos_axum::site_pkg_dir_service_route_path(&leptos_options),
            leptos_axum::site_pkg_dir_service(&leptos_options),
        )
        .fallback(leptos_axum::file_and_error_handler({
            let ga_measurement_id = ga_measurement_id.clone();
            let metadata_json = metadata_json.clone();
            move |options| {
                shell(options, ga_measurement_id.clone(), metadata_json.clone())
            }
        }))
        .with_state(leptos_options);

    // Merge REST API and Swagger UI on top (these take priority over Leptos fallback)
    let app = app
        .merge(server::site_routes(api_state.clone()))
        .merge(server::swagger_ui()) // Swagger UI at /swagger-ui
        .nest_service("/mcp", server::mcp::mcp_routes(api_state.clone())) // MCP Streamable HTTP
        .nest_service("/rest", server::api_routes(api_state.clone())) // REST API at /rest/*
        .layer(axum::middleware::from_fn_with_state(
            hash_files,
            server::cache_headers::pkg_cache_control,
        ))
        .layer(axum::middleware::from_fn_with_state(
            api_state,
            server::handlers::detail_export_middleware,
        ))
        .layer(axum::middleware::from_fn(
            server::detail_routes::normalize_detail_route,
        ));

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("listening on http://{}", &addr);
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}

/// Latest `rowupdate` across the exoplanets table and the 20 most recently
/// updated distinct planets, newest first.
#[cfg(feature = "ssr")]
fn catalog_update_activity(
    exoplanets_df: &polars::prelude::DataFrame,
) -> (Option<String>, Vec<(String, String)>) {
    use std::collections::HashMap;

    let (Ok(name_col), Ok(update_col)) = (
        exoplanets_df.column("pl_name"),
        exoplanets_df.column("rowupdate"),
    ) else {
        return (None, Vec::new());
    };
    let names = name_col.as_materialized_series();
    let updates = update_col.as_materialized_series();

    let mut latest_by_planet: HashMap<String, String> = HashMap::new();
    let mut data_updated: Option<String> = None;

    for idx in 0..names.len().min(updates.len()) {
        if updates.get(idx).is_ok_and(|v| v.is_null()) {
            continue;
        }
        let Ok(update) = updates.str_value(idx) else {
            continue;
        };
        let update = update.trim();
        if update.is_empty() {
            continue;
        }
        if data_updated
            .as_deref()
            .is_none_or(|current| update > current)
        {
            data_updated = Some(update.to_string());
        }
        let Ok(name) = names.str_value(idx) else {
            continue;
        };
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        latest_by_planet
            .entry(name.to_string())
            .and_modify(|current| {
                if update > current.as_str() {
                    *current = update.to_string();
                }
            })
            .or_insert_with(|| update.to_string());
    }

    let mut recent_planets: Vec<(String, String)> =
        latest_by_planet.into_iter().collect();
    recent_planets.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    recent_planets.truncate(20);

    (data_updated, recent_planets)
}

#[cfg(test)]
mod tests {
    use super::catalog_update_activity;
    use polars::prelude::*;

    #[test]
    fn null_rowupdate_is_not_latest_date() {
        let df = df!(
            "pl_name" => ["a b", "c d"],
            "rowupdate" => [Some("2026-12-17"), None::<&str>],
        )
        .unwrap();
        let (latest, recent) = catalog_update_activity(&df);
        assert_eq!(latest.as_deref(), Some("2026-12-17"));
        assert!(recent.iter().all(|(_, date)| date != "null"));
    }
}
