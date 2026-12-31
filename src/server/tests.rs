#[cfg(test)]
#[allow(clippy::module_inception)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Arc;

    use axum::{
        Router,
        body::Body,
        http::{Request, StatusCode, header},
        middleware,
    };
    use exo_types::metadata::ColumnMetadata;
    use polars::prelude::*;
    use serde_json::Value;
    use tower::ServiceExt;

    use crate::server::cache::{
        TableKind, build_host_detail_cache, build_insight_cache,
        build_table_cache, normalize_table_cache_key,
    };
    use crate::server::data::tables::{
        TableQuery, get_exoplanets_data, get_exoplanets_data_cached,
        get_exoplanets_website_data, get_exoplanets_website_data_cached,
        prewarm_default_pages,
    };
    use crate::server::functions::{
        DataStats, NewsArticle, NewsKind, NewsSummary, WorldRule, WorldTarget,
        compute_world_highlights,
    };
    use crate::server::handlers::{
        ApiState, build_atom_feed, build_sitemaps, get_exoplanets,
        get_exoplanets_schema, get_stellarhosts, get_stellarhosts_schema,
        site_routes,
    };

    fn date_sort_data() -> DataFrame {
        df! {
            "pl_name" => &["Undated", "Old-release", "Same-update", "New-release"],
            "hostname" => &["Host"; 4],
            "discoverymethod" => &["Transit"; 4],
            "disc_year" => &[2000i64, 2003, 2002, 2001],
            "pl_orbper" => &[1.0; 4],
            "pl_rade" => &[1.0; 4],
            "pl_bmasse" => &[1.0; 4],
            "rowupdate" => &[None, Some("2026-08-20"), Some("2026-08-20"), Some("2024-03-25")],
            "releasedate" => &["2026-09-01", "2020-01-01", "2021-01-01", "2026-09-01"],
        }.unwrap()
    }

    fn date_sort_query(page: usize, limit: usize) -> TableQuery {
        TableQuery {
            page,
            limit,
            sort_by: None,
            order: None,
            selected_columns: Some(vec!["pl_name".to_string()]),
            filter: None,
        }
    }

    #[test]
    fn table_website_date_sort_retains_nulls_and_stable_ties_across_pages() {
        let df = date_sort_data();
        let first =
            get_exoplanets_website_data(&df, date_sort_query(1, 2)).unwrap();
        let second =
            get_exoplanets_website_data(&df, date_sort_query(2, 2)).unwrap();
        assert_eq!(first.columns, ["pl_name"]);
        assert_eq!(first.total, 4);
        assert_eq!(first.total_all, 4);
        assert_eq!(first.rows[0]["pl_name"], "Old-release");
        assert_eq!(first.rows[1]["pl_name"], "Same-update");
        assert_eq!(second.rows[0]["pl_name"], "New-release");
        assert_eq!(second.rows[1]["pl_name"], "Undated");
        assert_eq!(second.total, 4);

        let mut query = date_sort_query(1, 10);
        query.filter = Some("release".to_string());
        let filtered = get_exoplanets_website_data(&df, query).unwrap();
        assert_eq!(filtered.total, 2);
        assert_eq!(filtered.total_all, 4);
        assert_eq!(filtered.rows[0]["pl_name"], "Old-release");
        assert_eq!(filtered.rows[1]["pl_name"], "New-release");
    }

    #[test]
    fn table_website_date_sort_default_columns_and_explicit_override() {
        let df = date_sort_data();
        let mut query = date_sort_query(1, 10);
        query.selected_columns = None;
        let default = get_exoplanets_website_data(&df, query).unwrap();
        assert!(default.columns.iter().any(|column| column == "rowupdate"));
        assert_eq!(default.rows[0]["pl_name"], "Old-release");
        assert!(default.rows[3]["rowupdate"].is_null());

        let mut query = date_sort_query(1, 10);
        query.sort_by = Some("disc_year".to_string());
        query.order = Some("asc".to_string());
        query.selected_columns =
            Some(vec!["pl_name".to_string(), "disc_year".to_string()]);
        let explicit = get_exoplanets_website_data(&df, query).unwrap();
        assert_eq!(explicit.rows[0]["pl_name"], "Undated");
        assert_eq!(explicit.rows[3]["pl_name"], "Old-release");
        assert_eq!(
            get_exoplanets_data(&df, date_sort_query(1, 10))
                .unwrap()
                .rows[0]["pl_name"],
            "Undated"
        );
    }

    #[tokio::test]
    async fn table_website_date_sort_cache_is_separate_from_rest() {
        let df = date_sort_data();
        let cache = build_table_cache(16);
        for website_first in [true, false] {
            cache.invalidate_all();
            let query = || {
                let mut query = date_sort_query(1, 10);
                query.sort_by = Some("rowupdate".to_string());
                query.order = Some("desc".to_string());
                query.selected_columns =
                    Some(vec!["pl_name".to_string(), "rowupdate".to_string()]);
                query
            };
            let (website, rest) = if website_first {
                let website =
                    get_exoplanets_website_data_cached(&df, &cache, query())
                        .await
                        .unwrap();
                let rest = get_exoplanets_data_cached(&df, &cache, query())
                    .await
                    .unwrap();
                (website, rest)
            } else {
                let rest = get_exoplanets_data_cached(&df, &cache, query())
                    .await
                    .unwrap();
                let website =
                    get_exoplanets_website_data_cached(&df, &cache, query())
                        .await
                        .unwrap();
                (website, rest)
            };
            assert_eq!(website.total, 4);
            assert_eq!(rest.total, 3);
            assert_eq!(website.rows[3]["pl_name"], "Undated");
            let cached = get_exoplanets_website_data_cached(&df, &cache, query())
                .await
                .unwrap();
            assert_eq!(cached.total, 4);
            assert_eq!(cached.rows, website.rows);
        }
    }

    fn create_test_state() -> ApiState {
        // Create test dataframes with all default columns that common.rs expects
        let stellarhosts_df = df! {
            "hostname" => &["HD 189733", "Kepler-22", "HD 209458"],
            "sy_dist" => &[19.3, 600.0, 47.9],
            "st_teff" => &[5040.0, 5518.0, 6092.0],
            "st_mass" => &[0.82, 0.97, 1.01],
            "sy_pnum" => &[1i64, 1i64, 1i64],
        }
        .unwrap();

        let exoplanets_df = df! {
            "pl_name" => &["HD 189733 b", "Kepler-22 b", "HD 209458 b"],
            "hostname" => &["HD 189733", "Kepler-22", "HD 209458"],
            "discoverymethod" => &["Radial Velocity", "Transit", "Transit"],
            "disc_year" => &[2005i64, 2011i64, 1999i64],
            "pl_orbper" => &[2.218, 289.9, 3.524],
            "pl_rade" => &[1.138, 2.38, 1.32],
            "pl_bmasse" => &[1.15, 2.25, 0.69],
            "rowupdate" => &[Some("2024-01-02"), Some("2025-06-07"), None],
        }
        .unwrap();
        let highlights = Arc::new(
            exo_core::highlights::HighlightIndex::build(&exoplanets_df).unwrap(),
        );

        let worlds = compute_world_highlights(&exoplanets_df, &stellarhosts_df);

        let sitemaps = build_sitemaps(
            "https://example.com",
            &stellarhosts_df,
            &exoplanets_df,
            &[],
        )
        .unwrap();

        ApiState {
            site_url: Arc::new("https://example.com".to_string()),
            sitemap_index_xml: Arc::new(sitemaps.index),
            sitemap_static_xml: Arc::new(sitemaps.static_pages),
            sitemap_entity_xml: Arc::new(
                sitemaps
                    .entity_sitemaps
                    .into_iter()
                    .map(|(filename, xml)| (filename, Arc::new(xml)))
                    .collect(),
            ),
            atom_feed_xml: Arc::new(build_atom_feed("https://example.com", &[])),
            stellarhosts_df: Arc::new(stellarhosts_df),
            exoplanets_df: Arc::new(exoplanets_df),
            stellarhosts_metadata: Arc::new(HashMap::new()),
            exoplanets_metadata: Arc::new(HashMap::new()),
            overview_stats: Arc::new(DataStats {
                stellarhosts_total: 3,
                exoplanets_total: 3,
                avg_stellar_temp: 0.0,
                avg_stellar_distance: 0.0,
                discovery_methods: vec![
                    ("Transit".to_string(), 2),
                    ("Radial Velocity".to_string(), 4),
                    ("Microlensing".to_string(), 3),
                    ("Imaging".to_string(), 5),
                    ("Pulsar Timing".to_string(), 6),
                    ("Astrometry".to_string(), 7),
                ],
                planet_size_categories: Vec::new(),
                planet_mass_bands: Vec::new(),
                stellar_classes: vec![
                    ("O".to_string(), 2),
                    ("B".to_string(), 3),
                    ("A".to_string(), 4),
                    ("F".to_string(), 5),
                    ("G".to_string(), 6),
                    ("K".to_string(), 7),
                    ("M".to_string(), 8),
                ],
                planet_temperature_bands: Vec::new(),
                detection_sources: Vec::new(),
                discovery_years: Vec::new(),
                orbital_period_buckets: Vec::new(),
                data_updated: None,
                recent_planets: Vec::new(),
                worlds,
            }),
            highlights,
            table_cache: build_table_cache(64),
            host_detail_cache: build_host_detail_cache(64),
            insight_cache: build_insight_cache(16),
            host_descriptions: Arc::new(HashMap::new()),
            news: Arc::new(Vec::new()),
        }
    }

    fn column_metadata(names: &[&str]) -> HashMap<String, ColumnMetadata> {
        names
            .iter()
            .map(|name| {
                (
                    (*name).to_string(),
                    ColumnMetadata {
                        name: (*name).to_string(),
                        description: None,
                        unit: None,
                        datatype: "double".to_string(),
                    },
                )
            })
            .collect()
    }

    #[tokio::test]
    async fn prewarm_fills_the_keys_the_table_pages_request() {
        let mut state = create_test_state();
        state.exoplanets_df = Arc::new(date_sort_data());
        state.stellarhosts_metadata = Arc::new(column_metadata(&[
            "hostname",
            "sy_dist",
            "st_teff",
            "st_tefferr1",
            "st_tefferr2",
            "st_tefflim",
            "st_mass",
            "sy_pnum",
        ]));
        state.exoplanets_metadata = Arc::new(column_metadata(&[
            "pl_name",
            "hostname",
            "discoverymethod",
            "disc_year",
            "pl_orbper",
            "pl_rade",
            "pl_radeerr1",
            "pl_bmasse",
            "rowupdate",
        ]));

        prewarm_default_pages(&state).await.unwrap();

        // What each page sends on a first visit: sort, order, and columns.
        let page_key = |table, sort: Option<&str>, order: &str, columns: &str| {
            normalize_table_cache_key(
                table,
                1,
                50,
                sort.map(str::to_string),
                Some(order.to_string()),
                Some(columns.split(',').map(str::to_string).collect()),
                None,
            )
        };
        let hosts = page_key(
            TableKind::StellarHosts,
            None,
            "asc",
            "hostname,sy_dist,st_teff,st_mass,sy_pnum,\
             st_tefferr1,st_tefferr2,st_tefflim",
        );
        let planets = page_key(
            TableKind::ExoplanetsWebsite,
            Some("rowupdate"),
            "desc",
            "pl_name,hostname,discoverymethod,disc_year,pl_orbper,pl_rade,\
             pl_bmasse,rowupdate,pl_radeerr1",
        );
        assert!(state.table_cache.get(&hosts).await.is_some());
        assert!(state.table_cache.get(&planets).await.is_some());
    }

    fn create_test_app() -> Router {
        let state = create_test_state();
        site_routes(state.clone())
            .merge(
                Router::new()
                    .route(
                        "/rest/stellarhosts",
                        axum::routing::get(get_stellarhosts),
                    )
                    .route("/rest/exoplanets", axum::routing::get(get_exoplanets))
                    .route(
                        "/rest/stellarhosts/schema",
                        axum::routing::get(get_stellarhosts_schema),
                    )
                    .route(
                        "/rest/exoplanets/schema",
                        axum::routing::get(get_exoplanets_schema),
                    )
                    .with_state(state.clone()),
            )
            .layer(middleware::from_fn_with_state(
                state,
                crate::server::handlers::detail_export_middleware,
            ))
    }

    #[tokio::test]
    async fn test_get_stellarhosts_default() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/rest/stellarhosts")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();

        assert_eq!(json["data"].as_array().unwrap().len(), 3);
        assert_eq!(json["total"], 3);
        assert_eq!(json["total_all"], 3);
        assert_eq!(json["page"], 1);
        assert_eq!(json["limit"], 50);

        // Check that default columns are returned
        let columns = json["columns"].as_array().unwrap();
        let column_names: Vec<&str> =
            columns.iter().filter_map(|c| c.as_str()).collect();
        assert!(column_names.contains(&"hostname"));
        assert!(column_names.contains(&"sy_dist"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn test_download_stellarhost_json_sets_attachment_headers() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/stellarhosts/HD%20189733.json")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "application/json; charset=utf-8"
        );
        assert_eq!(
            response.headers().get(header::CONTENT_DISPOSITION).unwrap(),
            "attachment; filename=\"stellarhost-HD_189733.json\""
        );

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();

        assert_eq!(json["hostname"], "HD 189733");
        assert_eq!(json["records"].as_array().unwrap().len(), 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn test_download_exoplanet_csv_exports_full_source_rows() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/exoplanets/Kepler-22%20b.csv")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/csv; charset=utf-8"
        );
        assert_eq!(
            response.headers().get(header::CONTENT_DISPOSITION).unwrap(),
            "attachment; filename=\"exoplanet-Kepler-22_b.csv\""
        );

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let csv = String::from_utf8(body.to_vec()).unwrap();

        assert!(csv.starts_with(
            "pl_name,hostname,discoverymethod,disc_year,pl_orbper,pl_rade,pl_bmasse,rowupdate\n"
        ));
        assert!(
            csv.contains("Kepler-22 b,Kepler-22,Transit,2011,289.9,2.38,2.25")
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn test_download_missing_detail_returns_not_found() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/exoplanets/Missing%20b.json")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_get_stellarhosts_with_columns() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/rest/stellarhosts?columns=hostname,st_teff")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();

        // Check only requested columns are in response
        let columns = json["columns"].as_array().unwrap();
        assert_eq!(columns.len(), 2);

        let column_names: Vec<&str> =
            columns.iter().filter_map(|c| c.as_str()).collect();
        assert!(column_names.contains(&"hostname"));
        assert!(column_names.contains(&"st_teff"));
        assert!(!column_names.contains(&"sy_dist"));
    }

    #[tokio::test]
    async fn test_get_stellarhosts_with_pagination() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/rest/stellarhosts?page=1&limit=2")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();

        assert_eq!(json["data"].as_array().unwrap().len(), 2);
        assert_eq!(json["total"], 3);
        assert_eq!(json["total_all"], 3);
        assert_eq!(json["page"], 1);
        assert_eq!(json["limit"], 2);
    }

    #[tokio::test]
    async fn test_get_stellarhosts_page_zero_reports_page_one() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/rest/stellarhosts?page=0&limit=2")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();

        assert_eq!(json["data"].as_array().unwrap().len(), 2);
        assert_eq!(json["page"], 1);
        assert_eq!(json["limit"], 2);
    }

    #[tokio::test]
    async fn test_get_stellarhosts_with_sorting() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/rest/stellarhosts?sort_by=sy_dist&order=asc")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();

        let data = json["data"].as_array().unwrap();
        assert_eq!(data[0]["hostname"], "HD 189733"); // dist = 19.3
        assert_eq!(data[1]["hostname"], "HD 209458"); // dist = 47.9
        assert_eq!(data[2]["hostname"], "Kepler-22"); // dist = 600.0
    }

    #[tokio::test]
    async fn test_get_exoplanets_default() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/rest/exoplanets")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();

        assert_eq!(json["data"].as_array().unwrap().len(), 3);
        assert_eq!(json["total"], 3);
        assert_eq!(json["total_all"], 3);

        // Check that default columns are returned
        let columns = json["columns"].as_array().unwrap();
        let column_names: Vec<&str> =
            columns.iter().filter_map(|c| c.as_str()).collect();
        assert!(column_names.contains(&"pl_name"));
        assert!(column_names.contains(&"hostname"));
    }

    #[tokio::test]
    async fn test_get_exoplanets_with_columns() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/rest/exoplanets?columns=pl_name,disc_year")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();

        // Check only requested columns
        let columns = json["columns"].as_array().unwrap();
        assert_eq!(columns.len(), 2);

        let column_names: Vec<&str> =
            columns.iter().filter_map(|c| c.as_str()).collect();
        assert!(column_names.contains(&"pl_name"));
        assert!(column_names.contains(&"disc_year"));
    }

    #[tokio::test]
    async fn test_get_exoplanets_with_sorting() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/rest/exoplanets?sort_by=disc_year&order=asc")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();

        let data = json["data"].as_array().unwrap();
        assert_eq!(data[0]["pl_name"], "HD 209458 b"); // 1999
        assert_eq!(data[1]["pl_name"], "HD 189733 b"); // 2005
        assert_eq!(data[2]["pl_name"], "Kepler-22 b"); // 2011
    }

    #[tokio::test]
    async fn test_get_stellarhosts_schema() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/rest/stellarhosts/schema")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();

        assert!(json["columns"].is_array());
        assert_eq!(json["total_rows"], 3);

        let columns = json["columns"].as_array().unwrap();
        let column_names: Vec<String> = columns
            .iter()
            .map(|col| col["name"].as_str().unwrap().to_string())
            .collect();

        assert!(column_names.contains(&"hostname".to_string()));
        assert!(column_names.contains(&"sy_dist".to_string()));
        assert!(column_names.contains(&"st_teff".to_string()));
    }

    #[tokio::test]
    async fn test_get_exoplanets_schema() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/rest/exoplanets/schema")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();

        assert!(json["columns"].is_array());
        assert_eq!(json["total_rows"], 3);

        let columns = json["columns"].as_array().unwrap();
        let column_names: Vec<String> = columns
            .iter()
            .map(|col| col["name"].as_str().unwrap().to_string())
            .collect();

        assert!(column_names.contains(&"pl_name".to_string()));
        assert!(column_names.contains(&"hostname".to_string()));
        assert!(column_names.contains(&"pl_orbper".to_string()));
    }

    #[tokio::test]
    async fn test_limit_capped_at_1000() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/rest/stellarhosts?limit=5000")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();

        // Limit should be capped at 1000
        assert_eq!(json["limit"], 1000);
    }

    #[tokio::test]
    async fn test_sitemap_index() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/sitemap-index.xml")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get("content-type").unwrap(),
            "application/xml; charset=utf-8"
        );

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let xml = String::from_utf8(body.to_vec()).unwrap();

        assert!(xml.contains("<sitemapindex"));
        assert!(xml.contains("https://example.com/sitemap-static.xml"));
        assert!(xml.contains("https://example.com/sitemap-stellarhosts-1.xml"));
        assert!(xml.contains("https://example.com/sitemap-exoplanets-1.xml"));
        assert!(!xml.contains("https://example.com/sitemap-stellarhosts.xml"));
        assert!(!xml.contains("https://example.com/sitemap-exoplanets.xml"));
        assert!(xml.contains("<lastmod>2025-06-07</lastmod>"));
        assert!(xml.contains(
            "<loc>https://example.com/sitemap-static.xml</loc>\n  </sitemap>"
        ));
    }

    #[tokio::test]
    async fn test_sitemap_static() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/sitemap-static.xml")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let xml = String::from_utf8(body.to_vec()).unwrap();

        assert!(xml.contains("<urlset"));
        assert!(xml.contains("<loc>https://example.com/</loc>"));
        assert!(xml.contains("<loc>https://example.com/zh-CN</loc>"));
        assert!(xml.contains("<loc>https://example.com/ja</loc>"));
        assert!(xml.contains("<loc>https://example.com/docs</loc>"));
        assert!(xml.contains("<loc>https://example.com/docs/cli</loc>"));
        assert!(xml.contains("<loc>https://example.com/docs/api</loc>"));
        assert!(xml.contains("<loc>https://example.com/docs/mcp</loc>"));
        assert!(xml.contains("<loc>https://example.com/stellarhosts</loc>"));
        assert!(xml.contains("<loc>https://example.com/exoplanets</loc>"));
        assert!(xml.contains("<loc>https://example.com/insights</loc>"));
        assert!(xml.contains(
            "<loc>https://example.com/insights/earth-like-planets</loc>"
        ));
        assert!(
            xml.contains(
                "<loc>https://example.com/insights/gas-giant-moons</loc>"
            )
        );
        assert!(xml.contains("<loc>https://example.com/learn</loc>"));
        assert!(xml.contains("<loc>https://example.com/learn/methods</loc>"));
        assert!(
            xml.contains("<loc>https://example.com/learn/methods/transit</loc>")
        );
        assert!(xml.contains("<loc>https://example.com/learn/stars</loc>"));
        assert!(xml.contains("<loc>https://example.com/learn/stars/k</loc>"));
        assert!(xml.contains("<loc>https://example.com/learn/glossary</loc>"));
        assert!(xml.contains("<loc>https://example.com/learn/worlds</loc>"));
        assert!(xml.contains(
            "<loc>https://example.com/insights/smallest-exoplanets-radius</loc>"
        ));
        assert!(xml.contains(
            "<loc>https://example.com/insights/largest-exoplanets-radius</loc>"
        ));
        assert!(xml.contains(
            "<loc>https://example.com/insights/most-distant-exoplanets</loc>"
        ));
        assert!(xml.contains(
            "<loc>https://example.com/insights/nearest-stellar-hosts</loc>"
        ));
        assert!(xml.contains(
            "<loc>https://example.com/insights/largest-planet-to-host-ratios</loc>"
        ));
        assert!(xml.contains(
            "<loc>https://example.com/insights/most-equal-star-planet-pairs</loc>"
        ));
        assert!(xml.contains(
            "<loc>https://example.com/insights/binary-star-systems</loc>"
        ));
        assert!(!xml.contains("<lastmod>"));
        assert!(!xml.contains("/stellarhosts/"));
        assert!(!xml.contains("/exoplanets/"));
        assert!(!xml.contains("/zh-CN/stellarhosts"));
        assert!(!xml.contains("/ja/exoplanets"));
    }

    #[tokio::test]
    async fn test_sitemap_stellarhosts() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/sitemap-stellarhosts-1.xml")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let xml = String::from_utf8(body.to_vec()).unwrap();

        assert!(xml.contains("<urlset"));
        assert!(
            xml.contains(
                "<loc>https://example.com/stellarhosts/HD%20189733</loc>"
            )
        );
        assert!(xml.contains("<lastmod>2025-06-07</lastmod>"));
        assert!(xml.contains(
            "<loc>https://example.com/stellarhosts/HD%20189733</loc>\n    <lastmod>2024-01-02</lastmod>"
        ));
        assert!(xml.contains(
            "<loc>https://example.com/stellarhosts/HD%20209458</loc>\n  </url>"
        ));
    }

    #[tokio::test]
    async fn test_sitemap_exoplanets() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/sitemap-exoplanets-1.xml")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let xml = String::from_utf8(body.to_vec()).unwrap();

        assert!(xml.contains("<urlset"));
        assert!(xml.contains(
            "<loc>https://example.com/exoplanets/HD%20189733%20b</loc>"
        ));
        assert!(xml.contains("<lastmod>2025-06-07</lastmod>"));
        assert!(xml.contains(
            "<loc>https://example.com/exoplanets/HD%20189733%20b</loc>\n    <lastmod>2024-01-02</lastmod>"
        ));
        assert!(xml.contains(
            "<loc>https://example.com/exoplanets/HD%20209458%20b</loc>\n  </url>"
        ));
    }

    #[tokio::test]
    async fn test_old_entity_sitemap_routes_return_not_found() {
        let app = create_test_app();

        for uri in ["/sitemap-stellarhosts.xml", "/sitemap-exoplanets.xml"] {
            let request =
                Request::builder().uri(uri).body(Body::empty()).unwrap();
            let response = app.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status(), StatusCode::NOT_FOUND);
        }
    }

    #[tokio::test]
    async fn test_unknown_entity_sitemap_chunk_returns_not_found() {
        let app = create_test_app();

        let request = Request::builder()
            .uri("/sitemap-exoplanets-999.xml")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn test_sitemap_entity_chunks_are_limited_and_indexed() {
        let hostnames = (0..1001)
            .map(|idx| format!("Host {idx}"))
            .collect::<Vec<_>>();
        let planet_names = (0..1001)
            .map(|idx| format!("Planet {idx} b"))
            .collect::<Vec<_>>();
        let stellarhosts_df = df! {
            "hostname" => hostnames,
        }
        .unwrap();
        let exoplanets_df = df! {
            "pl_name" => planet_names,
        }
        .unwrap();

        let sitemaps = build_sitemaps(
            "https://example.com",
            &stellarhosts_df,
            &exoplanets_df,
            &[],
        )
        .unwrap();

        assert!(
            sitemaps
                .index
                .contains("https://example.com/sitemap-static.xml")
        );
        assert!(
            sitemaps
                .index
                .contains("https://example.com/sitemap-stellarhosts-1.xml")
        );
        assert!(
            sitemaps
                .index
                .contains("https://example.com/sitemap-stellarhosts-2.xml")
        );
        assert!(
            sitemaps
                .index
                .contains("https://example.com/sitemap-exoplanets-1.xml")
        );
        assert!(
            sitemaps
                .index
                .contains("https://example.com/sitemap-exoplanets-2.xml")
        );
        assert!(!sitemaps.index.contains("sitemap-stellarhosts.xml"));
        assert!(!sitemaps.index.contains("sitemap-exoplanets.xml"));

        for xml in sitemaps.entity_sitemaps.values() {
            assert!(xml.matches("<url>").count() <= 1_000);
        }
    }

    #[test]
    fn test_sitemap_detail_urls_dedupe_and_use_path_segment_encoding() {
        let stellarhosts_df = df! {
            "hostname" => &["Kepler-55", "Kepler-55", "A/B?c#d&e%f"],
        }
        .unwrap();
        let exoplanets_df = df! {
            "pl_name" => &["51 Eri b", "51 Eri b", "Kepler-55 b"],
        }
        .unwrap();

        let sitemaps = build_sitemaps(
            "https://example.com",
            &stellarhosts_df,
            &exoplanets_df,
            &[],
        )
        .unwrap();
        let stellarhosts_xml = sitemaps
            .entity_sitemaps
            .get("sitemap-stellarhosts-1.xml")
            .unwrap();
        let exoplanets_xml = sitemaps
            .entity_sitemaps
            .get("sitemap-exoplanets-1.xml")
            .unwrap();

        assert_eq!(
            stellarhosts_xml.matches("/stellarhosts/Kepler-55").count(),
            1
        );
        assert_eq!(
            exoplanets_xml.matches("/exoplanets/51%20Eri%20b").count(),
            1
        );
        assert!(exoplanets_xml.contains("/exoplanets/Kepler-55%20b"));
        assert!(stellarhosts_xml.contains("/stellarhosts/A%2FB%3Fc%23d%26e%25f"));
    }

    #[test]
    fn test_sitemap_lastmod_uses_max_record_update_and_is_stable() {
        let stellarhosts_df = df! {
            "hostname" => &["Alpha", "Beta", "Gamma"],
        }
        .unwrap();
        let exoplanets_df = df! {
            "pl_name" => &[
                "Alpha b",
                "Alpha b",
                "Alpha c",
                "Beta b",
                "Gamma b",
            ],
            "hostname" => &["Alpha", "Alpha", "Alpha", "Beta", "Gamma"],
            "rowupdate" => &[
                Some("2024-01-02"),
                Some("2024-05-06"),
                Some("2023-12-31"),
                Some("2025-02-03 10:00:00"),
                None,
            ],
        }
        .unwrap();

        let first = build_sitemaps(
            "https://example.com",
            &stellarhosts_df,
            &exoplanets_df,
            &[],
        )
        .unwrap();
        let second = build_sitemaps(
            "https://example.com",
            &stellarhosts_df,
            &exoplanets_df,
            &[],
        )
        .unwrap();

        assert_eq!(first.index, second.index);
        assert_eq!(first.static_pages, second.static_pages);
        assert_eq!(first.entity_sitemaps, second.entity_sitemaps);

        let stellarhosts_xml =
            &first.entity_sitemaps["sitemap-stellarhosts-1.xml"];
        assert!(stellarhosts_xml.contains(
            "<loc>https://example.com/stellarhosts/Alpha</loc>\n    <lastmod>2024-05-06</lastmod>"
        ));
        assert!(stellarhosts_xml.contains(
            "<loc>https://example.com/stellarhosts/Beta</loc>\n    <lastmod>2025-02-03 10:00:00</lastmod>"
        ));
        assert!(stellarhosts_xml.contains(
            "<loc>https://example.com/stellarhosts/Gamma</loc>\n  </url>"
        ));

        let exoplanets_xml = &first.entity_sitemaps["sitemap-exoplanets-1.xml"];
        assert!(exoplanets_xml.contains(
            "<loc>https://example.com/exoplanets/Alpha%20b</loc>\n    <lastmod>2024-05-06</lastmod>"
        ));
        assert!(exoplanets_xml.contains(
            "<loc>https://example.com/exoplanets/Alpha%20c</loc>\n    <lastmod>2023-12-31</lastmod>"
        ));
        assert!(exoplanets_xml.contains(
            "<loc>https://example.com/exoplanets/Gamma%20b</loc>\n  </url>"
        ));

        assert!(first.index.contains(
            "https://example.com/sitemap-stellarhosts-1.xml</loc>\n    <lastmod>2025-02-03 10:00:00</lastmod>"
        ));
        assert!(first.index.contains(
            "https://example.com/sitemap-exoplanets-1.xml</loc>\n    <lastmod>2025-02-03 10:00:00</lastmod>"
        ));
        assert!(!first.static_pages.contains("<lastmod>"));
    }

    #[test]
    fn test_sitemap_missing_rowupdate_omits_lastmod() {
        let stellarhosts_df = df! {
            "hostname" => &["Solo"],
        }
        .unwrap();
        let null_updates = df! {
            "pl_name" => &["Solo b"],
            "hostname" => &["Solo"],
            "rowupdate" => &[None::<&str>],
        }
        .unwrap();
        let missing_column = df! {
            "pl_name" => &["Solo b"],
            "hostname" => &["Solo"],
        }
        .unwrap();

        for exoplanets_df in [&null_updates, &missing_column] {
            let sitemaps = build_sitemaps(
                "https://example.com",
                &stellarhosts_df,
                exoplanets_df,
                &[],
            )
            .unwrap();
            assert!(!sitemaps.index.contains("<lastmod>"));
            assert!(!sitemaps.static_pages.contains("<lastmod>"));
            for xml in sitemaps.entity_sitemaps.values() {
                assert!(!xml.contains("<lastmod>"));
            }
        }
    }

    #[leptos::prelude::component]
    fn TestLocaleSync() -> impl leptos::prelude::IntoView {
        use crate::i18n::use_i18n;
        use crate::locale::locale_from_path;
        use leptos::prelude::GetUntracked;
        use leptos_router::hooks::use_location;

        let location = use_location();
        let i18n = use_i18n();
        i18n.set_locale_untracked(locale_from_path(
            &location.pathname.get_untracked(),
        ));
        leptos::prelude::view! { <span></span> }
    }

    fn init_ssr_executor() {
        use leptos::prelude::*;

        // Route generation suppresses resource loads process-wide. Finish it
        // before any of these helpers starts rendering, even in parallel tests.
        static INIT: std::sync::Once = std::sync::Once::new();
        INIT.call_once(|| {
            let _ = leptos_axum::generate_route_list(|| view! { <div/> });
        });
    }

    fn render_detail_page(uri: &str, state: ApiState) -> String {
        use crate::components::exoplanet_detail::ExoplanetDetailPage;
        use crate::components::stellarhost_detail::StellarHostDetailPage;
        use crate::i18n::I18nContextProvider;
        use leptos::prelude::*;
        use leptos_router::SsrMode;
        use leptos_router::components::{Route, Router, Routes};
        use leptos_router::path;

        let uri = uri.to_string();
        std::thread::Builder::new()
            .stack_size(16 * 1024 * 1024)
            .spawn(move || {
                let runtime = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build()
                    .expect("test runtime");
                runtime.block_on(async move {
                    let _ = crate::server::data::details::get_stellar_host_detail_cached(
                        &state.stellarhosts_df,
                        &state.host_detail_cache,
                        &state.stellarhosts_metadata,
                        "Kepler-22",
                    )
                    .await;
                    tokio::task::LocalSet::new()
                        .run_until(async move {
                            init_ssr_executor();
                            let state_for_context = state.clone();
                            let handler =
                                leptos_axum::render_app_async_with_context(
                                    move || {
                                        provide_context(
                                            state_for_context.clone(),
                                        );
                                    },
                                    move || {
                                        view! {
                                            <html>
                                                <head></head>
                                                <body>
                                                    <I18nContextProvider enable_cookie=false>
                                                        <Router>
                                                            <TestLocaleSync/>
                                                            <Routes fallback=|| ()>
                                                                <Route path=path!("/exoplanets/:pl_name") view=|| view! { <ExoplanetDetailPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/ja/exoplanets/:pl_name") view=|| view! { <ExoplanetDetailPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/zh-CN/exoplanets/:pl_name") view=|| view! { <ExoplanetDetailPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/stellarhosts/:hostname") view=|| view! { <StellarHostDetailPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/ja/stellarhosts/:hostname") view=|| view! { <StellarHostDetailPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/zh-CN/stellarhosts/:hostname") view=|| view! { <StellarHostDetailPage/> } ssr=SsrMode::Async/>
                                                            </Routes>
                                                        </Router>
                                                    </I18nContextProvider>
                                                </body>
                                            </html>
                                        }
                                    },
                                );
                            let response = handler(
                                Request::builder()
                                    .uri(uri)
                                    .body(Body::empty())
                                    .unwrap(),
                            )
                            .await;
                            let body = axum::body::to_bytes(
                                response.into_body(),
                                usize::MAX,
                            )
                            .await
                            .unwrap();
                            String::from_utf8(body.to_vec()).unwrap()
                        })
                        .await
                })
            })
            .expect("render thread")
            .join()
            .expect("render thread panicked")
    }

    #[test]
    fn locale_detail_pages_emit_noindex_only_outside_english() {
        let state = create_test_state();
        for (path, expected_noindex) in [
            ("/exoplanets/Kepler-22%20b", false),
            ("/ja/exoplanets/Kepler-22%20b", true),
            ("/zh-CN/exoplanets/Kepler-22%20b", true),
            ("/stellarhosts/Kepler-22", false),
            ("/ja/stellarhosts/Kepler-22", true),
            ("/zh-CN/stellarhosts/Kepler-22", true),
        ] {
            let html = render_detail_page(path, state.clone());
            assert!(
                html.contains("<h1"),
                "expected rendered detail page for {path}: {html}"
            );
            assert_eq!(
                html.contains("content=\"noindex\""),
                expected_noindex,
                "unexpected robots meta for {path}"
            );
        }
    }

    #[test]
    fn stellarhost_detail_page_renders_single_h1_with_prose() {
        let mut state = create_test_state();
        let id = exo_core::selection::system_identifier("Kepler-22")
            .expect("system identifier");
        state.host_descriptions = Arc::new(HashMap::from([(
            id,
            crate::server::data::descriptions::render_description(
                "# Kepler-22\n\nProse paragraph.",
            ),
        )]));
        let html = render_detail_page("/stellarhosts/Kepler-22", state);
        assert_eq!(html.matches("<h1").count(), 1, "html: {html}");
        assert!(html.contains("<h2>Kepler-22</h2>"));
        assert!(html.contains("Prose paragraph."));
    }

    fn render_home_page(uri: &str, state: ApiState) -> (String, StatusCode) {
        use crate::components::overview::OverviewPage;
        use crate::i18n::I18nContextProvider;
        use leptos::prelude::*;
        use leptos_router::SsrMode;
        use leptos_router::StaticSegment;
        use leptos_router::components::{Route, Router, Routes};

        let uri = uri.to_string();
        std::thread::Builder::new()
            .stack_size(16 * 1024 * 1024)
            .spawn(move || {
                // With hydrate enabled, i18n's initialization effect writes
                // the locale while the homepage's Suspense children read it.
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("test runtime");
                runtime.block_on(async move {
                    tokio::task::LocalSet::new()
                        .run_until(async move {
                            init_ssr_executor();
                            let state_for_context = state.clone();
                            let handler =
                                leptos_axum::render_app_async_with_context(
                                    move || {
                                        provide_context(
                                            state_for_context.clone(),
                                        );
                                    },
                                    move || {
                                        view! {
                                            <html>
                                                <head></head>
                                                <body>
                                                    <I18nContextProvider enable_cookie=false>
                                                        <Router>
                                                            <TestLocaleSync/>
                                                            <Routes fallback=|| ()>
                                                                <Route path=StaticSegment("") view=|| view! { <OverviewPage/> } ssr=SsrMode::Async/>
                                                                <Route path=StaticSegment("zh-CN") view=|| view! { <OverviewPage/> } ssr=SsrMode::Async/>
                                                                <Route path=StaticSegment("ja") view=|| view! { <OverviewPage/> } ssr=SsrMode::Async/>
                                                            </Routes>
                                                        </Router>
                                                    </I18nContextProvider>
                                                </body>
                                            </html>
                                        }
                                    },
                                );
                            let response = handler(
                                Request::builder()
                                    .uri(uri)
                                    .body(Body::empty())
                                    .unwrap(),
                            )
                            .await;
                            let status = response.status();
                            let body = axum::body::to_bytes(
                                response.into_body(),
                                usize::MAX,
                            )
                            .await
                            .unwrap();
                            (String::from_utf8(body.to_vec()).unwrap(), status)
                        })
                        .await
                })
            })
            .expect("render thread")
            .join()
            .expect("render thread panicked")
    }

    fn render_learn_page(uri: &str, state: ApiState) -> (String, StatusCode) {
        use crate::components::learn::{
            LearnGlossaryPage, LearnMethodPage, LearnMethodsPage,
            LearnOverviewPage, LearnStarPage, LearnStarsPage, LearnWorldsPage,
        };
        use crate::i18n::I18nContextProvider;
        use leptos::prelude::*;
        use leptos_router::SsrMode;
        use leptos_router::components::{Route, Router, Routes};
        use leptos_router::path;

        let uri = uri.to_string();
        std::thread::Builder::new()
            .stack_size(16 * 1024 * 1024)
            .spawn(move || {
                let runtime = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build()
                    .expect("test runtime");
                runtime.block_on(async move {
                    tokio::task::LocalSet::new()
                        .run_until(async move {
                            init_ssr_executor();
                            let state_for_context = state.clone();
                            let handler =
                                leptos_axum::render_app_async_with_context(
                                    move || {
                                        provide_context(
                                            state_for_context.clone(),
                                        );
                                    },
                                    move || {
                                        view! {
                                            <html>
                                                <head></head>
                                                <body>
                                                    <I18nContextProvider enable_cookie=false>
                                                        <Router>
                                                            <TestLocaleSync/>
                                                            <Routes fallback=|| ()>
                                                                <Route path=path!("/learn") view=|| view! { <LearnOverviewPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/learn/methods") view=|| view! { <LearnMethodsPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/learn/methods/:slug") view=|| view! { <LearnMethodPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/learn/stars") view=|| view! { <LearnStarsPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/learn/stars/:slug") view=|| view! { <LearnStarPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/learn/glossary") view=|| view! { <LearnGlossaryPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/learn/worlds") view=|| view! { <LearnWorldsPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/zh-CN/learn") view=|| view! { <LearnOverviewPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/zh-CN/learn/methods") view=|| view! { <LearnMethodsPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/zh-CN/learn/methods/:slug") view=|| view! { <LearnMethodPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/zh-CN/learn/stars") view=|| view! { <LearnStarsPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/zh-CN/learn/stars/:slug") view=|| view! { <LearnStarPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/zh-CN/learn/glossary") view=|| view! { <LearnGlossaryPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/zh-CN/learn/worlds") view=|| view! { <LearnWorldsPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/ja/learn") view=|| view! { <LearnOverviewPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/ja/learn/methods") view=|| view! { <LearnMethodsPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/ja/learn/methods/:slug") view=|| view! { <LearnMethodPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/ja/learn/stars") view=|| view! { <LearnStarsPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/ja/learn/stars/:slug") view=|| view! { <LearnStarPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/ja/learn/glossary") view=|| view! { <LearnGlossaryPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/ja/learn/worlds") view=|| view! { <LearnWorldsPage/> } ssr=SsrMode::Async/>
                                                            </Routes>
                                                        </Router>
                                                    </I18nContextProvider>
                                                </body>
                                            </html>
                                        }
                                    },
                                );
                            let response = handler(
                                Request::builder()
                                    .uri(uri)
                                    .body(Body::empty())
                                    .unwrap(),
                            )
                            .await;
                            let status = response.status();
                            let body = axum::body::to_bytes(
                                response.into_body(),
                                usize::MAX,
                            )
                            .await
                            .unwrap();
                            (String::from_utf8(body.to_vec()).unwrap(), status)
                        })
                        .await
                })
            })
            .expect("render thread")
            .join()
            .expect("render thread panicked")
    }

    fn render_news_page(uri: &str, state: ApiState) -> (String, StatusCode) {
        use crate::components::news::{NewsArticlePage, NewsPage};
        use crate::i18n::I18nContextProvider;
        use leptos::prelude::*;
        use leptos_router::SsrMode;
        use leptos_router::components::{Route, Router, Routes};
        use leptos_router::path;

        let uri = uri.to_string();
        std::thread::Builder::new()
            .stack_size(16 * 1024 * 1024)
            .spawn(move || {
                let runtime = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build()
                    .expect("test runtime");
                runtime.block_on(async move {
                    tokio::task::LocalSet::new()
                        .run_until(async move {
                            init_ssr_executor();
                            let state_for_context = state.clone();
                            let handler =
                                leptos_axum::render_app_async_with_context(
                                    move || {
                                        provide_context(
                                            state_for_context.clone(),
                                        );
                                    },
                                    move || {
                                        view! {
                                            <html>
                                                <head></head>
                                                <body>
                                                    <I18nContextProvider enable_cookie=false>
                                                        <Router>
                                                            <TestLocaleSync/>
                                                            <Routes fallback=|| ()>
                                                                <Route path=path!("/news") view=|| view! { <NewsPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/news/:slug") view=|| view! { <NewsArticlePage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/zh-CN/news") view=|| view! { <NewsPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/zh-CN/news/:slug") view=|| view! { <NewsArticlePage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/ja/news") view=|| view! { <NewsPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/ja/news/:slug") view=|| view! { <NewsArticlePage/> } ssr=SsrMode::Async/>
                                                            </Routes>
                                                        </Router>
                                                    </I18nContextProvider>
                                                </body>
                                            </html>
                                        }
                                    },
                                );
                            let response = handler(
                                Request::builder()
                                    .uri(uri)
                                    .body(Body::empty())
                                    .unwrap(),
                            )
                            .await;
                            let status = response.status();
                            let body = axum::body::to_bytes(
                                response.into_body(),
                                usize::MAX,
                            )
                            .await
                            .unwrap();
                            (String::from_utf8(body.to_vec()).unwrap(), status)
                        })
                        .await
                })
            })
            .expect("render thread")
            .join()
            .expect("render thread panicked")
    }

    fn news_article(slug: &str, date: &str, kind: NewsKind) -> NewsArticle {
        NewsArticle {
            summary: NewsSummary {
                slug: slug.to_string(),
                title: format!("Title of {slug}"),
                date: date.to_string(),
                kind,
                summary: format!("Summary of {slug}"),
            },
            data_through: Some("2026-12-17".to_string()),
            planets: vec!["Kepler-22 b".to_string()],
            sources: vec!["https://example.com/source".to_string()],
            html: "<p>Article body</p>".to_string(),
        }
    }

    fn news_state() -> ApiState {
        let mut state = create_test_state();
        state.news = Arc::new(vec![
            news_article("digest", "2026-12-20", NewsKind::Weekly),
            news_article("papers", "2026-12-19", NewsKind::Arxiv),
        ]);
        state
    }

    #[test]
    fn news_list_filters_by_kind() {
        let state = news_state();
        for (path, digest, papers, empty) in [
            ("/news", true, true, false),
            ("/news?kind=weekly", true, false, false),
            ("/news?kind=arxiv", false, true, false),
            ("/news?kind=community", false, false, true),
            ("/news?kind=unknown", true, true, false),
        ] {
            let (html, status) = render_news_page(path, state.clone());
            assert_eq!(status, StatusCode::OK, "status for {path}");
            assert_eq!(html.matches("<h1").count(), 1, "h1 for {path}");
            let digest_title = ">Title of digest</h2>";
            let papers_title = ">Title of papers</h2>";
            assert_eq!(html.contains(digest_title), digest, "{path}");
            assert_eq!(html.contains(papers_title), papers, "{path}");
            assert_eq!(html.contains("No articles here yet"), empty, "{path}");
            if digest && papers {
                let (newer, older) = (
                    html.find(digest_title).unwrap(),
                    html.find(papers_title).unwrap(),
                );
                assert!(newer < older, "newest first for {path}");
            }
        }
    }

    #[test]
    fn news_article_renders_body_links_and_locale_robots() {
        let state = news_state();
        for (path, noindex, planet_href) in [
            ("/news/digest", false, "\"/exoplanets/Kepler-22%20b\""),
            (
                "/zh-CN/news/digest",
                true,
                "\"/zh-CN/exoplanets/Kepler-22%20b\"",
            ),
            ("/ja/news/digest", true, "\"/ja/exoplanets/Kepler-22%20b\""),
        ] {
            let (html, status) = render_news_page(path, state.clone());
            assert_eq!(status, StatusCode::OK, "status for {path}");
            assert_eq!(html.matches("<h1").count(), 1, "h1 for {path}");
            assert!(html.contains("<p>Article body</p>"), "body for {path}");
            assert!(html.contains(">Title of digest</h1>"), "title for {path}");
            assert!(html.contains(planet_href), "planet link for {path}");
            assert!(html.contains("https://example.com/source"), "{path}");
            assert!(
                html.contains("https://exodata.space/news/digest"),
                "canonical for {path}"
            );
            assert_eq!(html.contains("content=\"noindex\""), noindex, "{path}");
        }
    }

    #[test]
    fn news_list_locale_routes_show_english_text_noindex_and_english_canonical() {
        let state = news_state();
        for (path, noindex) in
            [("/news", false), ("/zh-CN/news", true), ("/ja/news", true)]
        {
            let (html, status) = render_news_page(path, state.clone());
            assert_eq!(status, StatusCode::OK, "status for {path}");
            assert_eq!(html.matches("<h1").count(), 1, "h1 for {path}");
            assert!(html.contains(">Exoplanet news</h1>"), "{path}");
            assert!(html.contains(">Title of digest</h2>"), "{path}");
            assert!(
                html.contains(
                    "href=\"https://exodata.space/news\" rel=\"canonical\""
                ),
                "canonical for {path}"
            );
            assert_eq!(html.contains("content=\"noindex\""), noindex, "{path}");
        }
    }

    #[test]
    fn news_unknown_slug_returns_not_found() {
        let (html, status) = render_news_page("/news/missing", news_state());
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(html.contains("Not Found"));
    }

    #[test]
    fn news_list_includes_atom_feed_alternate_link() {
        let state = news_state();
        for (path, hint) in [("/news", true), ("/news/digest", false)] {
            let (html, status) = render_news_page(path, state.clone());
            assert_eq!(status, StatusCode::OK, "{path}");
            assert!(html.contains("rel=\"alternate\""), "html: {html}");
            assert!(
                html.contains("type=\"application/atom+xml\""),
                "html: {html}"
            );
            assert!(html.contains("href=\"/news/feed.xml\""), "html: {html}");
            assert!(html.contains("title=\"Exodata news\""), "html: {html}");
            assert!(html.contains("class=\"news-feed-button\""), "html: {html}");
            assert!(html.contains("rel=\"external\""), "html: {html}");
            assert!(html.contains("aria-hidden=\"true\""), "html: {html}");
            assert!(html.contains(">RSS feed</span>"), "html: {html}");
            assert_eq!(
                html.contains("Follow new articles in any feed reader."),
                hint,
                "{path}"
            );
        }
    }

    #[tokio::test]
    async fn news_feed_route_serves_atom_with_content_type() {
        let app = create_test_app();
        let request = Request::builder()
            .uri("/news/feed.xml")
            .body(Body::empty())
            .unwrap();
        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "application/atom+xml; charset=utf-8"
        );

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let xml = String::from_utf8(body.to_vec()).unwrap();
        assert!(xml.contains("<feed xmlns=\"http://www.w3.org/2005/Atom\">"));
        assert!(xml.contains("<title>Exodata news</title>"));
        assert!(xml.contains("<id>https://example.com/news/feed.xml</id>"));
        assert!(xml.contains(
            "<link rel=\"self\" type=\"application/atom+xml\" href=\"https://example.com/news/feed.xml\"/>"
        ));
        assert!(xml.contains(
            "<link rel=\"alternate\" type=\"text/html\" href=\"https://example.com/news\"/>"
        ));
        assert!(xml.contains("<author>"));
        assert!(xml.contains("<updated>1970-01-01T00:00:00Z</updated>"));
        assert!(!xml.contains("<entry>"));
    }

    #[test]
    fn news_feed_orders_entries_and_escapes_values() {
        let mut first = news_article("digest", "2026-12-20", NewsKind::Weekly);
        first.summary.title = "A & B < C".to_string();
        first.summary.summary = "x < y & z".to_string();
        let second = news_article("papers", "2026-12-19", NewsKind::Arxiv);
        let xml = build_atom_feed("https://example.com", &[first, second]);

        assert!(xml.contains("<title>A &amp; B &lt; C</title>"));
        assert!(!xml.contains("A & B"));
        assert!(xml.contains("<summary>x &lt; y &amp; z</summary>"));
        assert!(xml.contains("<updated>2026-12-20T00:00:00Z</updated>"));
        assert!(xml.contains("<published>2026-12-20T00:00:00Z</published>"));
        assert!(xml.contains("<id>https://example.com/news/digest</id>"));
        assert!(xml.contains(
            "<link rel=\"alternate\" type=\"text/html\" href=\"https://example.com/news/digest\"/>"
        ));
        let digest = xml
            .find("<id>https://example.com/news/digest</id>")
            .unwrap();
        let papers = xml
            .find("<id>https://example.com/news/papers</id>")
            .unwrap();
        assert!(digest < papers, "newest first: {xml}");
    }

    #[test]
    fn news_sitemap_entries_use_article_dates() {
        let state = news_state();
        let sitemaps = build_sitemaps(
            "https://example.com",
            &state.stellarhosts_df,
            &state.exoplanets_df,
            &state.news,
        )
        .unwrap();
        for (path, date) in [
            ("/news", "2026-12-20"),
            ("/news/digest", "2026-12-20"),
            ("/news/papers", "2026-12-19"),
        ] {
            assert!(sitemaps.static_pages.contains(&format!(
                "<loc>https://example.com{path}</loc>\n    <lastmod>{date}</lastmod>"
            )));
        }
    }

    #[test]
    fn learn_pages_render_one_h1_and_live_counts() {
        let state = create_test_state();
        for (path, expected_count) in [
            (
                "/learn",
                "3 confirmed exoplanets and 3 host stars in the catalog.",
            ),
            (
                "/learn/methods",
                "3 confirmed exoplanets and 3 host stars in the catalog.",
            ),
            (
                "/learn/methods/transit",
                "2 planets in the catalog were found by this method.",
            ),
            (
                "/learn/methods/radial-velocity",
                "4 planets in the catalog were found by this method.",
            ),
            (
                "/learn/methods/microlensing",
                "3 planets in the catalog were found by this method.",
            ),
            (
                "/learn/methods/imaging",
                "5 planets in the catalog were found by this method.",
            ),
            (
                "/learn/methods/timing",
                "6 planets in the catalog were found by this method.",
            ),
            (
                "/learn/methods/astrometry",
                "7 planets in the catalog were found by this method.",
            ),
            (
                "/learn/stars",
                "3 confirmed exoplanets and 3 host stars in the catalog.",
            ),
            ("/learn/stars/o", "2 host stars of type O in the catalog."),
            ("/learn/stars/b", "3 host stars of type B in the catalog."),
            ("/learn/stars/a", "4 host stars of type A in the catalog."),
            ("/learn/stars/f", "5 host stars of type F in the catalog."),
            ("/learn/stars/g", "6 host stars of type G in the catalog."),
            ("/learn/stars/k", "7 host stars of type K in the catalog."),
            ("/learn/stars/m", "8 host stars of type M in the catalog."),
            (
                "/learn/glossary",
                "3 confirmed exoplanets and 3 host stars in the catalog.",
            ),
            (
                "/learn/worlds",
                "3 confirmed exoplanets and 3 host stars in the catalog.",
            ),
        ] {
            let (html, status) = render_learn_page(path, state.clone());
            assert_eq!(status, StatusCode::OK, "status for {path}: {html}");
            assert_eq!(
                html.matches("<h1").count(),
                1,
                "expected one <h1> for {path}: {html}"
            );
            assert!(
                html.contains(expected_count),
                "expected `{expected_count}` for {path}: {html}"
            );
        }
    }

    #[test]
    fn learn_unknown_slugs_return_not_found() {
        let state = create_test_state();
        for path in ["/learn/methods/not-a-method", "/learn/stars/z"] {
            let (html, status) = render_learn_page(path, state.clone());
            assert_eq!(
                status,
                StatusCode::NOT_FOUND,
                "status for {path}: {html}"
            );
            assert!(html.contains("Not Found"), "body for {path}: {html}");
        }
    }

    #[test]
    fn learn_locale_pages_emit_noindex_outside_english() {
        let state = create_test_state();
        for (path, expected_noindex) in [
            ("/learn", false),
            ("/learn/methods/transit", false),
            ("/learn/worlds", false),
            ("/ja/learn", true),
            ("/ja/learn/methods/transit", true),
            ("/ja/learn/worlds", true),
            ("/zh-CN/learn/stars/k", true),
        ] {
            let (html, status) = render_learn_page(path, state.clone());
            assert_eq!(status, StatusCode::OK, "status for {path}: {html}");
            assert_eq!(
                html.contains("content=\"noindex\""),
                expected_noindex,
                "unexpected robots meta for {path}"
            );
            if path == "/ja/learn/worlds" {
                assert!(html.contains("/ja/exoplanets/Kepler-22%20b"));
            }
        }
    }

    #[test]
    fn world_highlights_pick_rows_and_skip_missing_columns() {
        let exoplanets_df = df! {
            "pl_name" => &[
                "PSR B1257+12 b",
                "PSR B1257+12 c",
                "Hot b",
                "Big b",
                "Warm b",
            ],
            "discoverymethod" => &[
                "Pulsar Timing",
                "Pulsar Timing",
                "Transit",
                "Transit",
                "Radial Velocity",
            ],
            "disc_year" => &[1992i64, 1994, 2019, 2020, 2010],
            "pl_eqt" => &[400.0, 300.0, 4050.0, 1000.0, 800.0],
            "pl_rade" => &[1.0, 1.0, 1.5, 20.0, 2.0],
        }
        .unwrap();
        let stellarhosts_df = df! {
            "hostname" => &[
                "PSR B1257+12",
                "HD Many",
                "Kepler-16",
                "Close",
                "Other Binary",
            ],
            "sy_dist" => &[150.0, 100.0, 75.0, 1.3, 200.0],
            "sy_pnum" => &[2i64, 8, 1, 1, 4],
            "sy_snum" => &[1i64, 1, 2, 1, 2],
            "cb_flag" => &[0i64, 0, 1, 0, 0],
        }
        .unwrap();

        let worlds = compute_world_highlights(&exoplanets_df, &stellarhosts_df);
        let find = |rule: WorldRule| {
            worlds
                .iter()
                .find(|world| world.rule == rule)
                .unwrap_or_else(|| panic!("missing rule {rule:?}"))
        };

        let pulsar = find(WorldRule::PulsarTiming);
        assert_eq!(pulsar.name, "PSR B1257+12 b");
        assert_eq!(pulsar.value, "Pulsar Timing");
        assert_eq!(pulsar.target, WorldTarget::Exoplanet);

        let most = find(WorldRule::MostPlanets);
        assert_eq!(most.name, "HD Many");
        assert_eq!(most.value, "8 planets");
        assert_eq!(most.target, WorldTarget::StellarHost);

        let circumbinary = find(WorldRule::Circumbinary);
        // "Other Binary" has two stars and more planets but no cb_flag.
        assert_eq!(circumbinary.name, "Kepler-16");
        assert_eq!(circumbinary.value, "2 stars · 1 planet");
        assert_eq!(circumbinary.target, WorldTarget::StellarHost);

        let nearest = find(WorldRule::Nearest);
        assert_eq!(nearest.name, "Close");
        assert_eq!(nearest.value, "1.3 pc");
        assert_eq!(nearest.target, WorldTarget::StellarHost);

        let hottest = find(WorldRule::Hottest);
        assert_eq!(hottest.name, "Hot b");
        assert_eq!(hottest.value, "4050 K");
        assert_eq!(hottest.target, WorldTarget::Exoplanet);

        let largest = find(WorldRule::Largest);
        assert_eq!(largest.name, "Big b");
        assert_eq!(largest.value, "20.00 R⊕");
        assert_eq!(largest.target, WorldTarget::Exoplanet);

        let sparse_exoplanets = df! {
            "pl_name" => &["Solo b"],
        }
        .unwrap();
        let sparse_hosts = df! {
            "hostname" => &["Solo"],
        }
        .unwrap();
        assert!(
            compute_world_highlights(&sparse_exoplanets, &sparse_hosts)
                .is_empty()
        );

        let fixture_worlds = &create_test_state().overview_stats.worlds;
        assert!(
            fixture_worlds
                .iter()
                .any(|world| world.rule == WorldRule::Nearest
                    && world.name == "HD 189733")
        );
        assert!(fixture_worlds.iter().any(|world| {
            world.rule == WorldRule::Largest && world.name == "Kepler-22 b"
        }));
        assert!(
            !fixture_worlds
                .iter()
                .any(|world| world.rule == WorldRule::PulsarTiming)
        );
        assert!(
            !fixture_worlds
                .iter()
                .any(|world| world.rule == WorldRule::Circumbinary)
        );
    }

    #[test]
    fn learn_worlds_page_shows_fixture_rule_cards() {
        let state = create_test_state();
        let (html, status) = render_learn_page("/learn/worlds", state);
        assert_eq!(status, StatusCode::OK, "body: {html}");
        assert_eq!(html.matches("<h1").count(), 1, "html: {html}");
        assert!(html.contains("Host with most planets"));
        assert!(html.contains("Nearest system"));
        assert!(html.contains("Largest planet"));
        assert!(html.contains("Kepler-22 b"));
        assert!(html.contains("/exoplanets/Kepler-22%20b"));
        assert!(html.contains("HD 189733"));
        assert!(html.contains("/stellarhosts/HD%20189733"));
        assert!(html.contains(
            "The planet with the largest measured radius in the catalog."
        ));
        assert!(html.contains("world-card__symbol"), "html: {html}");
        for symbol in ["⊛", "◎", "⬤"] {
            assert!(
                html.contains(symbol),
                "missing world symbol `{symbol}`: {html}"
            );
        }
    }

    #[test]
    fn homepage_renders_six_science_blocks_and_links() {
        let state = create_test_state();
        let (html, status) = render_home_page("/", state);
        assert_eq!(status, StatusCode::OK, "body: {html}");
        assert_eq!(html.matches("<h1").count(), 1, "html: {html}");
        for heading in [
            "What are exoplanets",
            "Discovery methods",
            "Star spectral types",
            "Interesting worlds",
            "Glossary",
            "Get the data",
        ] {
            assert!(
                html.contains(heading),
                "missing heading `{heading}`: {html}"
            );
        }
        for href in [
            "/learn",
            "/learn/methods",
            "/learn/stars",
            "/learn/worlds",
            "/learn/glossary",
            "/docs",
        ] {
            assert!(
                html.contains(&format!("href=\"{href}\"")),
                "missing link to {href}: {html}"
            );
        }

        let stellar_start =
            html.find("Stellar Classes").expect("stellar section title");
        let stellar_end = html[stellar_start..]
            .find("Discovery Methods")
            .map(|offset| stellar_start + offset)
            .unwrap_or(html.len());
        let stellar_section = &html[stellar_start..stellar_end];
        assert_eq!(
            stellar_section.matches("class=\"group stat-row\"").count(),
            5,
            "stellar section: {stellar_section}"
        );
        assert!(stellar_section.contains("A — white A-type star"));
        assert!(stellar_section.contains("M — red dwarf"));
        assert!(!stellar_section.contains("O — blue O-type star"));
        assert!(!stellar_section.contains("B — blue-white B-type star"));

        assert!(html.contains("world-card__symbol"), "html: {html}");
        assert!(html.contains("⊛"), "html: {html}");
        assert!(html.contains("◎"), "html: {html}");
        assert!(html.contains("⬤"), "html: {html}");
    }

    #[test]
    fn homepage_hides_zero_host_stellar_classes() {
        let mut state = create_test_state();
        let mut stats = (*state.overview_stats).clone();
        stats.stellar_classes = vec![
            ("O".to_string(), 0),
            ("B".to_string(), 0),
            ("A".to_string(), 4),
            ("F".to_string(), 5),
            ("G".to_string(), 6),
            ("K".to_string(), 7),
            ("M".to_string(), 8),
        ];
        state.overview_stats = Arc::new(stats);

        let (html, status) = render_home_page("/", state);
        assert_eq!(status, StatusCode::OK, "body: {html}");
        assert!(
            !html.contains("href=\"/learn/stars/o\""),
            "zero-host O class should be hidden: {html}"
        );
        assert!(
            !html.contains("href=\"/learn/stars/b\""),
            "zero-host B class should be hidden: {html}"
        );
        assert!(html.contains("href=\"/learn/stars/a\""), "html: {html}");
        assert!(html.contains("href=\"/learn/stars/m\""), "html: {html}");
        assert!(html.contains("star-swatch"), "html: {html}");
    }

    fn render_insight_page(uri: &str, state: ApiState) -> String {
        use crate::components::insights::{
            EarthLikePlanetsPage, ExomoonHostsPage,
        };
        use crate::i18n::I18nContextProvider;
        use leptos::prelude::*;
        use leptos_router::SsrMode;
        use leptos_router::components::{Route, Router, Routes};
        use leptos_router::path;

        let uri = uri.to_string();
        std::thread::Builder::new()
            .stack_size(16 * 1024 * 1024)
            .spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("test runtime");
                runtime.block_on(async move {
                    tokio::task::LocalSet::new()
                        .run_until(async move {
                            init_ssr_executor();
                            let state_for_context = state.clone();
                            let handler =
                                leptos_axum::render_app_async_with_context(
                                    move || {
                                        provide_context(
                                            state_for_context.clone(),
                                        );
                                    },
                                    move || {
                                        view! {
                                            <html>
                                                <head></head>
                                                <body>
                                                    <I18nContextProvider enable_cookie=false>
                                                        <Router>
                                                            <TestLocaleSync/>
                                                            <Routes fallback=|| ()>
                                                                <Route path=path!("/insights/earth-like-planets") view=|| view! { <EarthLikePlanetsPage/> } ssr=SsrMode::Async/>
                                                                <Route path=path!("/insights/gas-giant-moons") view=|| view! { <ExomoonHostsPage/> } ssr=SsrMode::Async/>
                                                            </Routes>
                                                        </Router>
                                                    </I18nContextProvider>
                                                </body>
                                            </html>
                                        }
                                    },
                                );
                            let response = handler(
                                Request::builder()
                                    .uri(uri)
                                    .body(Body::empty())
                                    .unwrap(),
                            )
                            .await;
                            let body = axum::body::to_bytes(
                                response.into_body(),
                                usize::MAX,
                            )
                            .await
                            .unwrap();
                            String::from_utf8(body.to_vec()).unwrap()
                        })
                        .await
                })
            })
            .expect("render thread")
            .join()
            .expect("render thread panicked")
    }

    #[test]
    fn insight_pages_emit_social_meta() {
        let state = create_test_state();
        for path in ["/insights/gas-giant-moons", "/insights/earth-like-planets"]
        {
            let html = render_insight_page(path, state.clone());
            assert!(
                html.contains(&format!(
                    "<meta property=\"og:url\" content=\"https://exodata.space{path}\""
                )),
                "missing og:url for {path}: {html}"
            );
        }
    }

    #[test]
    fn shell_links_stylesheet_exactly_once() {
        use leptos::config::LeptosOptions;

        std::thread::Builder::new()
            .stack_size(16 * 1024 * 1024)
            .spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("test runtime");
                runtime.block_on(async move {
                    tokio::task::LocalSet::new()
                        .run_until(async move {
                            init_ssr_executor();
                            let options = LeptosOptions::builder()
                                .output_name("exodata")
                                .build();
                            let handler =
                                leptos_axum::render_app_async_with_context(
                                    || {
                                        leptos::prelude::provide_context(
                                            crate::metadata::AppMetadata::default(
                                            ),
                                        );
                                    },
                                    move || {
                                        crate::app::shell(
                                            options.clone(),
                                            None,
                                            "{}".to_string(),
                                        )
                                    },
                                );
                            let response = handler(
                                Request::builder()
                                    .uri("/__missing__")
                                    .body(Body::empty())
                                    .unwrap(),
                            )
                            .await;
                            let body = axum::body::to_bytes(
                                response.into_body(),
                                usize::MAX,
                            )
                            .await
                            .unwrap();
                            let html = String::from_utf8(body.to_vec()).unwrap();
                            assert_eq!(
                                html.matches("href=\"/pkg/exodata.css\"").count(),
                                1,
                                "html: {html}"
                            );
                            assert_eq!(
                                html.matches("id=\"leptos\"").count(),
                                1,
                                "html: {html}"
                            );
                        })
                        .await
                })
            })
            .expect("render thread")
            .join()
            .expect("render thread panicked");
    }
}
