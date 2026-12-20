use axum::{
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::Response,
};

pub const IMMUTABLE_CACHE_CONTROL: &str = "public, max-age=31536000, immutable";
pub const NO_CACHE_CONTROL: &str = "no-cache";

const HASH_LEN: usize = 22;
const HASHED_EXTENSIONS: [&str; 4] = ["js", "wasm", "css", "json"];

pub async fn pkg_cache_control(
    State(hash_files): State<bool>,
    request: Request,
    next: Next,
) -> Response {
    let path = request.uri().path().to_string();
    if !path.starts_with("/pkg/") {
        return next.run(request).await;
    }

    let hashed = hash_files && is_hashed_pkg_path(&path);
    let mut response = next.run(request).await;
    let cacheable = hashed
        && (response.status().is_success()
            || response.status() == StatusCode::NOT_MODIFIED);
    let value = if cacheable {
        IMMUTABLE_CACHE_CONTROL
    } else {
        NO_CACHE_CONTROL
    };
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static(value));
    response
}

fn is_hashed_pkg_path(path: &str) -> bool {
    let Some(name) = path.strip_prefix("/pkg/") else {
        return false;
    };
    if name.is_empty() || name.contains('/') {
        return false;
    }
    let Some((stem, extension)) = name.rsplit_once('.') else {
        return false;
    };
    if !HASHED_EXTENSIONS.contains(&extension) {
        return false;
    }
    let Some((prefix, hash)) = stem.rsplit_once('.') else {
        return false;
    };
    if prefix.is_empty()
        || prefix.ends_with('.')
        || hash.len() != HASH_LEN
        || !hash.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
        })
    {
        return false;
    }
    // The unhashed split loader uses 22 underscores as its placeholder.
    hash.bytes().any(|byte| byte.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Router,
        body::Body,
        http::{Request, StatusCode, header},
        middleware,
        routing::get,
    };
    use tower::ServiceExt;

    const HASHED_JS: &str = "/pkg/exodata.ggDhvpmda13u8L1bXtZ5TQ.js";
    const HASHED_CSS: &str = "/pkg/exodata.HGmlGSiEpFFO1tdnqnlpFw.css";
    const UNHASHED_SPLIT: &str =
        "/pkg/split___news_lazy_view_8025283572958807883.wasm";

    fn app(hash_files: bool, status: StatusCode) -> Router {
        Router::new()
            .route("/pkg/{*path}", get(move || async move { status }))
            .fallback(move || async move { status })
            .layer(middleware::from_fn_with_state(
                hash_files,
                pkg_cache_control,
            ))
    }

    async fn response(app: Router, uri: &str) -> Response {
        app.oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    fn cache_control(response: &Response) -> Option<&str> {
        response
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok())
    }

    #[tokio::test]
    async fn hashed_files_are_immutable_when_hashing_is_on() {
        for uri in [
            HASHED_JS,
            "/pkg/exodata.8Lh71NbCNbUVLJuFyE3jGw.wasm",
            HASHED_CSS,
            "/pkg/__wasm_split.vEP9DMwIaoz5C0Sy4S8HOA.js",
            "/pkg/__wasm_split_manifest.T-9Ly31XcnAETd3r4bgb0g.json",
            "/pkg/chunk_19.qPXet9zP1d2DpCmIumA55g.wasm",
            "/pkg/split___news_lazy_view_8025283572958807883.Kh6yrHasfNIzxUzWqSb-iQ.wasm",
        ] {
            let res = response(app(true, StatusCode::OK), uri).await;
            assert_eq!(res.status(), StatusCode::OK);
            assert_eq!(
                cache_control(&res),
                Some(IMMUTABLE_CACHE_CONTROL),
                "{uri}"
            );
        }
    }

    #[tokio::test]
    async fn unhashed_split_snippets_and_unknown_files_are_no_cache() {
        for uri in [
            "/pkg/exodata.js",
            "/pkg/exodata.wasm",
            "/pkg/exodata.css",
            "/pkg/__wasm_split.______________________.js",
            "/pkg/__wasm_split_manifest.json",
            UNHASHED_SPLIT,
            "/pkg/snippets/exodata-web-4573265ea7e0e262/inline0.js",
            "/pkg/missing.js",
            "/pkg/",
        ] {
            let res = response(app(true, StatusCode::OK), uri).await;
            assert_eq!(cache_control(&res), Some(NO_CACHE_CONTROL), "{uri}");
        }
    }

    #[tokio::test]
    async fn hashed_names_are_no_cache_when_hashing_is_off() {
        for uri in [HASHED_JS, HASHED_CSS, UNHASHED_SPLIT] {
            let res = response(app(false, StatusCode::OK), uri).await;
            assert_eq!(cache_control(&res), Some(NO_CACHE_CONTROL), "{uri}");
        }
    }

    #[tokio::test]
    async fn error_responses_under_pkg_are_no_cache() {
        for status in [StatusCode::NOT_FOUND, StatusCode::INTERNAL_SERVER_ERROR] {
            let res = response(app(true, status), HASHED_JS).await;
            assert_eq!(res.status(), status);
            assert_eq!(cache_control(&res), Some(NO_CACHE_CONTROL));
        }
    }

    #[tokio::test]
    async fn not_modified_keeps_the_policy_of_the_200_response() {
        let res = response(app(true, StatusCode::NOT_MODIFIED), HASHED_JS).await;
        assert_eq!(res.status(), StatusCode::NOT_MODIFIED);
        assert_eq!(cache_control(&res), Some(IMMUTABLE_CACHE_CONTROL));

        let res =
            response(app(true, StatusCode::NOT_MODIFIED), UNHASHED_SPLIT).await;
        assert_eq!(cache_control(&res), Some(NO_CACHE_CONTROL));

        let res = response(app(false, StatusCode::NOT_MODIFIED), HASHED_JS).await;
        assert_eq!(cache_control(&res), Some(NO_CACHE_CONTROL));
    }

    #[tokio::test]
    async fn non_pkg_paths_are_untouched() {
        let app = Router::new()
            .fallback(|| async {
                (StatusCode::OK, [(header::CACHE_CONTROL, "handler-policy")])
            })
            .layer(middleware::from_fn_with_state(true, pkg_cache_control));
        for uri in ["/", "/pkg", "/pkgs/exodata.ggDhvpmda13u8L1bXtZ5TQ.js"] {
            let res = response(app.clone(), uri).await;
            assert_eq!(cache_control(&res), Some("handler-policy"), "{uri}");
        }
    }
}
