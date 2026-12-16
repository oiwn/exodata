use crate::i18n::use_i18n;
use crate::locale::localized_path;
use crate::metadata_helpers::title_with_site;
use leptos::error::Errors;
use leptos::prelude::*;
use leptos_meta::{Meta, Title};
use leptos_router::components::A;
use std::fmt;

#[derive(Clone, Debug)]
pub enum AppError {
    NotFound,
    InternalServerError,
}

impl AppError {
    pub fn status_code(&self) -> u16 {
        match self {
            AppError::NotFound => 404,
            AppError::InternalServerError => 500,
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::NotFound => write!(f, "Not Found"),
            AppError::InternalServerError => write!(f, "Unable to Load Profile"),
        }
    }
}

impl std::error::Error for AppError {}

pub fn app_error_view(error: AppError) -> AnyView {
    let mut errors = Errors::default();
    errors.insert_with_default_key(error);
    view! { <ErrorTemplate outside_errors=errors/> }.into_any()
}

#[component]
pub fn ErrorTemplate(
    #[prop(optional)] outside_errors: Option<Errors>,
    #[prop(optional)] errors: Option<RwSignal<Errors>>,
) -> impl IntoView {
    let errors = match outside_errors {
        Some(e) => RwSignal::new(e),
        None => match errors {
            Some(e) => e,
            None => panic!("No Errors found and we expected errors!"),
        },
    };
    let errors = errors.get_untracked();

    let errors: Vec<AppError> = errors
        .into_iter()
        .filter_map(|(_k, v)| v.downcast_ref::<AppError>().cloned())
        .collect();

    let primary_error = errors
        .first()
        .cloned()
        .unwrap_or(AppError::InternalServerError);
    let locale = use_i18n().get_locale_untracked();
    let overview_href = localized_path("/", locale);
    let hosts_href = localized_path("/stellarhosts", locale);
    let planets_href = localized_path("/exoplanets", locale);

    #[cfg(feature = "ssr")]
    {
        use axum::http::StatusCode;
        use leptos_axum::ResponseOptions;
        let response = use_context::<ResponseOptions>();
        if let Some(response) = response {
            let status = StatusCode::from_u16(primary_error.status_code())
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            response.set_status(status);
        }
    }

    let error_code = primary_error.status_code().to_string();
    let error_code_badge = error_code.clone();
    let error_title = primary_error.to_string();
    let eyebrow = if matches!(primary_error, AppError::NotFound) {
        "Uncharted Route"
    } else {
        "Application Error"
    };
    let description = if matches!(primary_error, AppError::NotFound) {
        "The page you requested is not in this catalog. The route may be incorrect, or the object may not have a published page yet."
    } else {
        "We could not load this profile right now. Please try again, or return to the catalog."
    };
    let region_detail = if matches!(primary_error, AppError::NotFound) {
        "No published page at this path"
    } else {
        "Profile temporarily unavailable"
    };

    view! {
        <Title text=title_with_site(&error_title)/>
        <Meta name="robots" content="noindex"/>
        <div class="min-h-[calc(100vh-8rem)]">
            <div class="error-page__container">
                <A
                    href=overview_href.clone()
                    attr:class="error-page__back-link"
                >
                    <span>"←"</span>
                    <span>"Back to Overview"</span>
                </A>

                <section class="error-card">
                    <div class="error-card__glow"></div>
                    <div class="error-card__blob--amber"></div>
                    <div class="error-card__blob--blue"></div>

                    <div class="error-card__grid">
                        <div class="space-y-6">
                            <div class="error-eyebrow">
                                <span class="error-eyebrow__dot"></span>
                                <span>{eyebrow}</span>
                            </div>

                            <div class="space-y-3">
                                <div class="error-card__code">
                                    {error_code_badge}
                                </div>
                                <h1 class="error-card__title">
                                    {error_title}
                                </h1>
                                <p class="error-card__description">
                                    {description}
                                </p>
                            </div>

                            <div class="error-info-grid">
                                <InfoCard
                                    label="Status"
                                    value=error_code.clone()
                                    detail="HTTP response code"
                                />
                                <InfoCard
                                    label="Suggested"
                                    value="Overview".to_string()
                                    detail="Start from the main catalog"
                                />
                                <InfoCard
                                    label="Browse"
                                    value="Tables".to_string()
                                    detail="Jump to stellar hosts or exoplanets"
                                />
                            </div>

                            <div class="error-card__actions">
                                <A
                                    href=overview_href
                                    attr:class="error-action--primary"
                                >
                                    <span>"Open Overview"</span>
                                </A>
                                <A
                                    href=hosts_href
                                    attr:class="error-action--secondary"
                                >
                                    <span>"Browse Stellar Hosts"</span>
                                </A>
                                <A
                                    href=planets_href
                                    attr:class="error-action--secondary"
                                >
                                    <span>"Browse Exoplanets"</span>
                                </A>
                            </div>
                        </div>

                        <div class="error-visual">
                            <div class="error-visual__glow"></div>
                            <div class="error-visual__stage">
                                <div class="error-planet__core"></div>
                                <div class="error-planet__ring--outer"></div>
                                <div class="error-planet__ring--tilted"></div>
                                <div class="error-planet__moon--blue"></div>
                                <div class="error-planet__moon--slate"></div>
                                <div class="error-region">
                                    <div class="error-region__label">
                                        "Approximate Region"
                                    </div>
                                    <div class="error-region__value">
                                        {region_detail}
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </section>
            </div>
        </div>
    }
}

#[component]
fn InfoCard(
    label: &'static str,
    value: String,
    detail: &'static str,
) -> impl IntoView {
    view! {
        <div class="error-info-card">
            <div class="error-info-card__label">
                {label}
            </div>
            <div class="error-info-card__value">
                {value}
            </div>
            <div class="error-info-card__detail">
                {detail}
            </div>
        </div>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::i18n::{I18nContextProvider, Locale};
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use leptos_router::components::Router;

    async fn render(error: AppError, locale: Locale) -> (String, StatusCode) {
        tokio::task::LocalSet::new()
            .run_until(async move {
                // Route registration initializes the SSR executor before rendering.
                let _ = leptos_axum::generate_route_list(|| view! { <div/> });
                let handler = leptos_axum::render_app_async_with_context(
                    || {},
                    move || {
                        let error = error.clone();
                        view! {
                        <html>
                            <head></head>
                            <body>
                        <I18nContextProvider enable_cookie=false>
                            <Router>
                                {move || {
                                    use_i18n().set_locale(locale);
                                    app_error_view(error.clone())
                                }}
                            </Router>
                        </I18nContextProvider>
                            </body>
                        </html>
                        }
                    },
                );
                let response = handler(
                    Request::builder().uri("/").body(Body::empty()).unwrap(),
                )
                .await;
                let status = response.status();
                let body = axum::body::to_bytes(response.into_body(), usize::MAX)
                    .await
                    .unwrap();
                (String::from_utf8(body.to_vec()).unwrap(), status)
            })
            .await
    }

    #[tokio::test]
    async fn detail_error_template_returns_404_and_locale_recovery_links() {
        let (html, status) = render(AppError::NotFound, Locale::ja).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(html.contains("Not Found"));
        assert!(html.contains("href=\"/ja/stellarhosts\""));
        assert!(html.contains("href=\"/ja/exoplanets\""));
        assert!(!html.contains("error running server function"));
    }

    #[tokio::test]
    async fn detail_error_template_returns_500_without_not_found_copy() {
        let (html, status) =
            render(AppError::InternalServerError, Locale::en).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(html.contains("Unable to Load Profile"));
        assert!(html.contains("Please try again"));
        assert!(!html.contains("No published page at this path"));
    }
}
