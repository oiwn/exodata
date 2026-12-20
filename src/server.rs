// Server functions module - compiled on both client and server
// #[server] macro handles conditional compilation of function bodies
pub mod functions;

// Server-only modules
#[cfg(feature = "ssr")]
pub mod data;

#[cfg(feature = "ssr")]
pub mod cache;

#[cfg(feature = "ssr")]
pub mod cache_headers;

#[cfg(feature = "ssr")]
pub mod handlers;

#[cfg(feature = "ssr")]
pub mod detail_routes;

#[cfg(feature = "ssr")]
pub mod mcp;

#[cfg(feature = "ssr")]
pub mod stellarhost_canonical;

#[cfg(feature = "ssr")]
pub mod exoplanet_canonical;

#[cfg(test)]
mod tests;

#[cfg(feature = "ssr")]
use axum::Router;
#[cfg(feature = "ssr")]
pub use handlers::ApiState;
#[cfg(feature = "ssr")]
pub use utoipa_swagger_ui::SwaggerUi;

#[cfg(feature = "ssr")]
pub fn api_routes(state: ApiState) -> Router {
    handlers::api_routes(state)
}

#[cfg(feature = "ssr")]
pub fn site_routes(state: ApiState) -> Router {
    handlers::site_routes(state)
}

#[cfg(feature = "ssr")]
pub fn swagger_ui() -> SwaggerUi {
    handlers::swagger_ui()
}
