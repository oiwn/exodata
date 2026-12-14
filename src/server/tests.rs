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
    use crate::server::functions::DataStats;
    use crate::server::handlers::{
        ApiState, build_sitemaps, get_exoplanets, get_exoplanets_schema,
        get_stellarhosts, get_stellarhosts_schema, site_routes,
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
        }
        .unwrap();

        let sitemaps = build_sitemaps(
            "https://example.com",
            "2026-01-15",
            &stellarhosts_df,
            &exoplanets_df,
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
            stellarhosts_df: Arc::new(stellarhosts_df),
            exoplanets_df: Arc::new(exoplanets_df),
            stellarhosts_metadata: Arc::new(HashMap::new()),
            exoplanets_metadata: Arc::new(HashMap::new()),
            overview_stats: Arc::new(DataStats {
                stellarhosts_total: 0,
                exoplanets_total: 0,
                avg_stellar_temp: 0.0,
                avg_stellar_distance: 0.0,
                discovery_methods: Vec::new(),
                planet_size_categories: Vec::new(),
                planet_mass_bands: Vec::new(),
                stellar_classes: Vec::new(),
                planet_temperature_bands: Vec::new(),
                detection_sources: Vec::new(),
                discovery_years: Vec::new(),
                orbital_period_buckets: Vec::new(),
            }),
            table_cache: build_table_cache(64),
            host_detail_cache: build_host_detail_cache(64),
            insight_cache: build_insight_cache(16),
            host_descriptions: Arc::new(HashMap::new()),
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
            "pl_name,hostname,discoverymethod,disc_year,pl_orbper,pl_rade,pl_bmasse\n"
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
        assert!(xml.contains("<lastmod>2026-01-15</lastmod>"));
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
        assert!(xml.contains("<lastmod>2026-01-15</lastmod>"));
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
        assert!(xml.contains("<lastmod>2026-01-15</lastmod>"));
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
        assert!(xml.contains("<lastmod>2026-01-15</lastmod>"));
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
            "2026-01-15",
            &stellarhosts_df,
            &exoplanets_df,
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
            "2026-01-15",
            &stellarhosts_df,
            &exoplanets_df,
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
}
