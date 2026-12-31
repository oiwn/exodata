use crate::components::{
    about::AboutLazy,
    docs::DocsLazy,
    exoplanet_detail::ExoplanetDetailLazy,
    exoplanets_table::ExoplanetsTableLazy,
    footer::VersionFooter,
    google_analytics::GoogleAnalytics,
    insights::{
        EarthLikePlanetsLazy, ExomoonHostsLazy, InsightDetailLazy, InsightsLazy,
    },
    learn::{
        LearnGlossaryLazy, LearnMethodLazy, LearnMethodsLazy, LearnOverviewLazy,
        LearnStarLazy, LearnStarsLazy, LearnWorldsLazy,
    },
    navbar::Navbar,
    news::{NewsArticleLazy, NewsLazy},
    overview::OverviewLazy,
    stellarhost_detail::StellarHostDetailLazy,
    stellarhosts_table::StellarHostsTableLazy,
};
use crate::error_template::{AppError, ErrorTemplate};
use crate::metadata::{METADATA_SCRIPT_ID, provide_app_metadata_store};
use crate::metadata_helpers::SITE_NAME;
use crate::{i18n::*, locale::locale_from_path};

use leptos::error::Errors;
use leptos::hydration::HydrationScripts;
use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::Lazy;
use leptos_router::SsrMode;
use leptos_router::StaticSegment;
use leptos_router::components::*;
use leptos_router::path;

pub fn shell(
    options: LeptosOptions,
    ga_measurement_id: Option<String>,
    metadata_json: String,
) -> impl IntoView {
    let metadata_json = metadata_json.replace("</", "<\\/");

    view! {
        <!DOCTYPE html>
        <html>
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <link rel="preconnect" href="https://fonts.googleapis.com"/>
                <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="anonymous"/>
                <link
                    rel="stylesheet"
                    href="https://fonts.googleapis.com/css2?family=IBM+Plex+Mono:wght@400;500&family=IBM+Plex+Sans:wght@400;500;600&display=swap"
                />
                <script id=METADATA_SCRIPT_ID type="application/json">
                    {metadata_json}
                </script>
                <script>"document.documentElement.classList.add('pre-hydration')"</script>
                <AutoReload options=options.clone() />
                <HydrationScripts options=options.clone() />
                <HashedStylesheet id="leptos" options=options.clone() />
                {ga_measurement_id.map(|id| view! { <GoogleAnalytics measurement_id=id /> })}
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_app_metadata_store();
    let (is_routing, set_is_routing) = signal(false);

    view! {
        <Title text=SITE_NAME/>

        <I18nContextProvider enable_cookie=false set_lang_attr_on_html=true>
            // content for this welcome page
            <Router set_is_routing=set_is_routing>
                <LocaleSync/>
                <RouteProgress is_routing=is_routing/>
                <Backdrop/>
                // Navigation bar (must be inside Router to use location)
                <Navbar/>

                <main role="main">
                    <Routes fallback=|| {
                    let mut outside_errors = Errors::default();
                    outside_errors.insert_with_default_key(AppError::NotFound);
                    view! {
                        <ErrorTemplate outside_errors/>
                    }
                    .into_view()
                }>
                <Route path=StaticSegment("") view={Lazy::<OverviewLazy>::new()} ssr=SsrMode::Async/>
                <Route
                    path=StaticSegment("stellarhosts")
                    view={Lazy::<StellarHostsTableLazy>::new()}
                    ssr=SsrMode::Async
                />
                <Route path=path!("/stellarhosts/:hostname") view={Lazy::<StellarHostDetailLazy>::new()} ssr=SsrMode::Async/>
                <Route
                    path=StaticSegment("exoplanets")
                    view={Lazy::<ExoplanetsTableLazy>::new()}
                    ssr=SsrMode::Async
                />
                <Route path=path!("/exoplanets/:pl_name") view={Lazy::<ExoplanetDetailLazy>::new()} ssr=SsrMode::Async/>
                <Route path=StaticSegment("insights") view={Lazy::<InsightsLazy>::new()} ssr=SsrMode::Async/>
                <Route path=path!("/insights/earth-like-planets") view={Lazy::<EarthLikePlanetsLazy>::new()} ssr=SsrMode::Async/>
                <Route path=path!("/insights/gas-giant-moons") view={Lazy::<ExomoonHostsLazy>::new()} ssr=SsrMode::Async/>
                <Route path=path!("/insights/:slug") view={Lazy::<InsightDetailLazy>::new()} ssr=SsrMode::Async/>
                <Route path=StaticSegment("docs") view={Lazy::<DocsLazy>::new()} ssr=SsrMode::Async/>
                <Route path=path!("/docs/:slug") view={Lazy::<DocsLazy>::new()} ssr=SsrMode::Async/>
                <Route path=StaticSegment("learn") view={Lazy::<LearnOverviewLazy>::new()} ssr=SsrMode::Async/>
                <Route path=path!("/learn/methods") view={Lazy::<LearnMethodsLazy>::new()} ssr=SsrMode::Async/>
                <Route path=path!("/learn/methods/:slug") view={Lazy::<LearnMethodLazy>::new()} ssr=SsrMode::Async/>
                <Route path=path!("/learn/stars") view={Lazy::<LearnStarsLazy>::new()} ssr=SsrMode::Async/>
                <Route path=path!("/learn/stars/:slug") view={Lazy::<LearnStarLazy>::new()} ssr=SsrMode::Async/>
                <Route path=path!("/learn/glossary") view={Lazy::<LearnGlossaryLazy>::new()} ssr=SsrMode::Async/>
                <Route path=path!("/learn/worlds") view={Lazy::<LearnWorldsLazy>::new()} ssr=SsrMode::Async/>
                <Route path=StaticSegment("news") view={Lazy::<NewsLazy>::new()} ssr=SsrMode::Async/>
                <Route path=path!("/news/:slug") view={Lazy::<NewsArticleLazy>::new()} ssr=SsrMode::Async/>
                <Route path=StaticSegment("about") view={Lazy::<AboutLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=StaticSegment("zh-CN") view={Lazy::<OverviewLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/stellarhosts") view={Lazy::<StellarHostsTableLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/stellarhosts/:hostname") view={Lazy::<StellarHostDetailLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/exoplanets") view={Lazy::<ExoplanetsTableLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/exoplanets/:pl_name") view={Lazy::<ExoplanetDetailLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/insights") view={Lazy::<InsightsLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/insights/:slug") view={Lazy::<InsightDetailLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/docs") view={Lazy::<DocsLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/docs/:slug") view={Lazy::<DocsLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/learn") view={Lazy::<LearnOverviewLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/learn/methods") view={Lazy::<LearnMethodsLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/learn/methods/:slug") view={Lazy::<LearnMethodLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/learn/stars") view={Lazy::<LearnStarsLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/learn/stars/:slug") view={Lazy::<LearnStarLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/learn/glossary") view={Lazy::<LearnGlossaryLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/learn/worlds") view={Lazy::<LearnWorldsLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/news") view={Lazy::<NewsLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/news/:slug") view={Lazy::<NewsArticleLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/zh-CN/about") view={Lazy::<AboutLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=StaticSegment("ja") view={Lazy::<OverviewLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/stellarhosts") view={Lazy::<StellarHostsTableLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/stellarhosts/:hostname") view={Lazy::<StellarHostDetailLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/exoplanets") view={Lazy::<ExoplanetsTableLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/exoplanets/:pl_name") view={Lazy::<ExoplanetDetailLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/insights") view={Lazy::<InsightsLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/insights/:slug") view={Lazy::<InsightDetailLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/docs") view={Lazy::<DocsLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/docs/:slug") view={Lazy::<DocsLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/learn") view={Lazy::<LearnOverviewLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/learn/methods") view={Lazy::<LearnMethodsLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/learn/methods/:slug") view={Lazy::<LearnMethodLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/learn/stars") view={Lazy::<LearnStarsLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/learn/stars/:slug") view={Lazy::<LearnStarLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/learn/glossary") view={Lazy::<LearnGlossaryLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/learn/worlds") view={Lazy::<LearnWorldsLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/news") view={Lazy::<NewsLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/news/:slug") view={Lazy::<NewsArticleLazy>::new()} ssr=SsrMode::Async/>
                    <Route path=path!("/ja/about") view={Lazy::<AboutLazy>::new()} ssr=SsrMode::Async/>
                    </Routes>
                </main>

                <VersionFooter/>
            </Router>
        </I18nContextProvider>
    }
}

/// Thin accent bar at the top edge while client-side navigation runs.
#[component]
fn RouteProgress(#[prop(into)] is_routing: Signal<bool>) -> impl IntoView {
    view! {
        <div
            class="route-progress"
            class:route-progress--active=move || is_routing.get()
            aria-hidden="true"
        ></div>
    }
}

/// Decorative fixed layers behind every page; styled in `style/components/backdrop.css`.
#[component]
fn Backdrop() -> impl IntoView {
    view! {
        <div class="backdrop" aria-hidden="true">
            <div class="backdrop__grid"></div>
            <div class="backdrop__voronoi"></div>
            <div class="backdrop__grain"></div>
        </div>
    }
}

#[component]
fn LocaleSync() -> impl IntoView {
    use leptos_router::hooks::use_location;

    let location = use_location();
    let i18n = use_i18n();
    i18n.set_locale_untracked(locale_from_path(
        &location.pathname.get_untracked(),
    ));

    Effect::new(move |_| {
        i18n.set_locale(locale_from_path(&location.pathname.get()));
    });
}
