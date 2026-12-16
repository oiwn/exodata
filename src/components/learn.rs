use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};
use leptos_router::LazyRoute;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use leptos_router::lazy_route;

use crate::error_template::{AppError, app_error_view};
use crate::i18n::*;
use crate::locale::localized_path;
use crate::metadata_helpers::{
    canonical_url, encode_path_segment, title_with_site,
};
use crate::server::functions::{DataStats, get_stats};

pub mod methods;
pub mod pictograms;
pub mod stars;
pub mod worlds;

pub use worlds::{LearnWorldsLazy, LearnWorldsPage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LearnKind {
    Method,
    Star,
    Topic,
}

pub struct LearnSection {
    pub heading: &'static str,
    pub paragraphs: &'static [&'static str],
    pub bullets: &'static [&'static str],
}

#[derive(Clone, Copy)]
pub enum LearnCount {
    None,
    Method(&'static [&'static str]),
    StarClass(&'static str),
}

#[derive(Clone, Copy)]
pub enum LearnCatalog {
    Exoplanets {
        column: &'static str,
        value: &'static str,
    },
    StellarHosts {
        column: &'static str,
        value: &'static str,
    },
}

pub struct LearnPage {
    pub slug: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub keywords: &'static [&'static str],
    pub kind: LearnKind,
    pub intro: &'static str,
    pub sections: &'static [LearnSection],
    pub count: LearnCount,
    pub catalog: LearnCatalog,
}

pub struct GlossaryTerm {
    pub id: &'static str,
    pub term: &'static str,
    pub definition: &'static str,
}

pub static GLOSSARY: &[GlossaryTerm] = &[
    GlossaryTerm {
        id: "transit",
        term: "Transit",
        definition: "When a planet passes directly in front of its host star as seen from Earth, blocking a small, periodic fraction of the star's light.",
    },
    GlossaryTerm {
        id: "radial-velocity",
        term: "Radial velocity",
        definition: "The speed of an object along the observer's line of sight. In the radial velocity method, the host star's periodic line-of-sight wobble reveals an orbiting planet.",
    },
    GlossaryTerm {
        id: "microlensing",
        term: "Microlensing",
        definition: "The temporary brightening of a distant background star when a foreground star's gravity bends and magnifies its light. A foreground planet can add a brief anomaly to the light curve.",
    },
    GlossaryTerm {
        id: "direct-imaging",
        term: "Direct imaging",
        definition: "Detecting light from a planet itself, separated from its star's glare, usually at infrared wavelengths and wide orbital separations.",
    },
    GlossaryTerm {
        id: "pulsar-timing",
        term: "Pulsar timing",
        definition: "Measuring small variations in the arrival time of a pulsar's regular radio pulses. A companion planet slightly shifts the pulsar and produces a periodic timing signal.",
    },
    GlossaryTerm {
        id: "astrometry",
        term: "Astrometry",
        definition: "Precise measurement of a star's position on the sky over time. A planet's gravitational pull makes the host star trace a tiny orbit around the system's center of mass.",
    },
    GlossaryTerm {
        id: "au",
        term: "Astronomical unit (AU)",
        definition: "The average distance from Earth to the Sun, about 149.6 million kilometers. It is the standard unit for orbital distances within planetary systems.",
    },
    GlossaryTerm {
        id: "earth-radius",
        term: "Earth radius (R⊕)",
        definition: "The mean radius of Earth, used as a convenient unit for comparing planet sizes. A planet's radius is often combined with its mass to estimate its bulk density.",
    },
    GlossaryTerm {
        id: "jupiter-mass",
        term: "Jupiter mass (M_J)",
        definition: "The mass of Jupiter, used as a unit for massive planets and substellar companions. It is roughly 318 times the mass of Earth.",
    },
    GlossaryTerm {
        id: "spectral-type",
        term: "Spectral type",
        definition: "A classification of stars by surface temperature and spectral features, traditionally ordered O, B, A, F, G, K, M from hottest to coolest. Each main-sequence class has characteristic temperature, color, mass, and lifetime.",
    },
    GlossaryTerm {
        id: "effective-temperature",
        term: "Effective temperature",
        definition: "The temperature of a blackbody that would radiate the same total energy per unit area as a star's surface. It is measured in kelvin and sets a star's color and spectral type.",
    },
    GlossaryTerm {
        id: "equilibrium-temperature",
        term: "Equilibrium temperature",
        definition: "The theoretical temperature of a planet if incoming stellar energy were balanced by thermal emission, neglecting the details of its atmosphere and internal heat. It depends on the host star's luminosity and the planet's distance, and on how much light the planet reflects.",
    },
    GlossaryTerm {
        id: "orbital-period",
        term: "Orbital period",
        definition: "The time a planet takes to complete one orbit around its host star or, for a circumbinary planet, around the central binary.",
    },
    GlossaryTerm {
        id: "eccentricity",
        term: "Eccentricity",
        definition: "A measure of how far an orbit deviates from a circle, from 0 for a circular orbit toward values below 1 for increasingly stretched ellipses. It affects a planet's seasonal distance and temperature variations.",
    },
    GlossaryTerm {
        id: "habitable-zone",
        term: "Habitable zone",
        definition: "The range of orbital distances around a star where a planet could in principle maintain liquid water on its surface. Its location depends on the star's luminosity and the planet's atmosphere; being in the zone does not by itself establish habitability.",
    },
    GlossaryTerm {
        id: "host-star",
        term: "Host star",
        definition: "The star (or stellar system) that a planet orbits. In this catalog, stellar hosts are listed with their measured temperature, mass, distance, and other properties when available.",
    },
    GlossaryTerm {
        id: "circumbinary",
        term: "Circumbinary planet",
        definition: "A planet that orbits two stars together rather than a single star. Circumbinary planets move around the center of mass of the stellar pair and can be detected through timing variations or transits.",
    },
];

pub fn method_path(slug: &str) -> String {
    format!("/learn/methods/{slug}")
}

pub fn star_path(slug: &str) -> String {
    format!("/learn/stars/{slug}")
}

pub fn page_path(page: &LearnPage) -> String {
    match page.kind {
        LearnKind::Method => method_path(page.slug),
        LearnKind::Star => star_path(page.slug),
        LearnKind::Topic => "/learn".to_string(),
    }
}

pub fn catalog_href(catalog: &LearnCatalog, locale: Locale) -> String {
    match catalog {
        LearnCatalog::Exoplanets { column, value } => format!(
            "{}?columns={column},pl_name,hostname,disc_year,pl_orbper,pl_rade,pl_bmasse,rowupdate&filter={}",
            localized_path("/exoplanets", locale),
            encode_path_segment(value)
        ),
        LearnCatalog::StellarHosts { column, value } => format!(
            "{}?columns={column},hostname,sy_dist,st_teff,st_mass,sy_pnum&filter={}",
            localized_path("/stellarhosts", locale),
            encode_path_segment(value)
        ),
    }
}

pub fn method_planet_count(stats: &DataStats, names: &[&str]) -> usize {
    stats
        .discovery_methods
        .iter()
        .filter(|(method, _)| {
            names
                .iter()
                .any(|name| name.eq_ignore_ascii_case(method.trim()))
        })
        .map(|(_, count)| *count)
        .sum()
}

pub fn star_host_count(stats: &DataStats, class: &str) -> usize {
    stats
        .stellar_classes
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(class))
        .map(|(_, count)| *count)
        .unwrap_or(0)
}

fn count_text(page: &LearnPage, stats: &DataStats) -> String {
    match page.count {
        LearnCount::Method(names) => format!(
            "{} planets in the catalog were found by this method.",
            method_planet_count(stats, names)
        ),
        LearnCount::StarClass(class) => format!(
            "{} host stars of type {class} in the catalog.",
            star_host_count(stats, class)
        ),
        LearnCount::None => totals_text(stats),
    }
}

fn totals_text(stats: &DataStats) -> String {
    format!(
        "{} confirmed exoplanets and {} host stars in the catalog.",
        stats.exoplanets_total, stats.stellarhosts_total
    )
}

pub fn short_count(page: &LearnPage, stats: &DataStats) -> Option<String> {
    match page.count {
        LearnCount::Method(names) => {
            Some(format!("{} planets", method_planet_count(stats, names)))
        }
        LearnCount::StarClass(class) => {
            Some(format!("{} host stars", star_host_count(stats, class)))
        }
        LearnCount::None => None,
    }
}

#[derive(Clone)]
pub struct LearnOverviewLazy;

#[lazy_route]
impl LazyRoute for LearnOverviewLazy {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! { <LearnOverviewPage/> }.into_any()
    }
}

#[derive(Clone)]
pub struct LearnMethodsLazy;

#[lazy_route]
impl LazyRoute for LearnMethodsLazy {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! { <LearnMethodsPage/> }.into_any()
    }
}

#[derive(Clone)]
pub struct LearnMethodLazy;

#[lazy_route]
impl LazyRoute for LearnMethodLazy {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! { <LearnMethodPage/> }.into_any()
    }
}

#[derive(Clone)]
pub struct LearnStarsLazy;

#[lazy_route]
impl LazyRoute for LearnStarsLazy {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! { <LearnStarsPage/> }.into_any()
    }
}

#[derive(Clone)]
pub struct LearnStarLazy;

#[lazy_route]
impl LazyRoute for LearnStarLazy {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! { <LearnStarPage/> }.into_any()
    }
}

#[derive(Clone)]
pub struct LearnGlossaryLazy;

#[lazy_route]
impl LazyRoute for LearnGlossaryLazy {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! { <LearnGlossaryPage/> }.into_any()
    }
}

#[component]
fn LearnMeta(
    #[prop(into)] title: String,
    #[prop(into)] description: String,
    #[prop(into)] path: String,
    locale: Locale,
) -> impl IntoView {
    let noindex = !matches!(locale, Locale::en);
    let localized = localized_path(&path, locale);
    view! {
        <Title text=title_with_site(&title)/>
        <Meta name="description" content=description/>
        <Link rel="canonical" href=canonical_url(&localized)/>
        {noindex.then(|| view! { <Meta name="robots" content="noindex"/> })}
    }
}

#[component]
fn LearnTotals() -> impl IntoView {
    let stats_resource =
        Resource::new(move || (), move |_| async move { get_stats().await });

    view! {
        <Suspense fallback=|| view! { <p class="learn-count">"Loading catalog counts…"</p> }>
            {move || {
                stats_resource
                    .get()
                    .map(|result| match result {
                        Ok(stats) => view! { <p class="learn-count">{totals_text(&stats)}</p> }.into_any(),
                        Err(_) => view! { <p class="learn-count">"Catalog counts are temporarily unavailable."</p> }.into_any(),
                    })
            }}
        </Suspense>
    }
}

#[component]
fn LearnPageCount(page: &'static LearnPage) -> impl IntoView {
    let stats_resource =
        Resource::new(move || (), move |_| async move { get_stats().await });

    view! {
        <Suspense fallback=|| view! { <p class="learn-count">"Loading catalog counts…"</p> }>
            {move || {
                stats_resource
                    .get()
                    .map(|result| match result {
                        Ok(stats) => view! { <p class="learn-count">{count_text(page, &stats)}</p> }.into_any(),
                        Err(_) => view! { <p class="learn-count">"Catalog counts are temporarily unavailable."</p> }.into_any(),
                    })
            }}
        </Suspense>
    }
}

#[component]
pub fn LearnOverviewPage() -> impl IntoView {
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();
    let title = t_string!(i18n, learn.overview_title);

    view! {
        <LearnMeta
            title=title
            description="Learn how exoplanets are discovered, how stellar spectral types shape planetary systems, and what common astronomy terms mean."
            path="/learn"
            locale
        />

        <div class="learn-page">
            <div class="learn-page__container learn-page__container--wide">
                <header class="learn-hero">
                    <p class="learn-eyebrow">{t_string!(i18n, learn.title)}</p>
                    <h1 class="learn-hero__title">{title}</h1>
                    <p class="learn-lead">
                        "An exoplanet is a planet that orbits a star other than the Sun. Thousands of confirmed exoplanets are now known, ranging from rocky worlds smaller than Earth to gas giants several times the mass of Jupiter. They have been found by several independent methods, each sensitive to different kinds of planets and orbits."
                    </p>
                    <p class="learn-lead">
                        "This section explains how those discovery methods work, what the main stellar spectral types are like as planet hosts, and what the terms used across the catalog mean. The pages below link to live filtered views of the catalog data."
                    </p>
                    <LearnTotals/>
                </header>

                <section class="learn-section">
                    <div class="learn-section__header">
                        <h2 class="learn-section__title">{t_string!(i18n, learn.methods_title)}</h2>
                        <A href=localized_path("/learn/methods", locale) attr:class="learn-section__link">
                            {t_string!(i18n, learn.browse_catalog)}
                        </A>
                    </div>
                    <div class="learn-grid">
                        {methods::PAGES.iter().map(|&page| view! {
                            <LearnCard page />
                        }).collect::<Vec<_>>()}
                    </div>
                </section>

                <section class="learn-section">
                    <div class="learn-section__header">
                        <h2 class="learn-section__title">{t_string!(i18n, learn.stars_title)}</h2>
                        <A href=localized_path("/learn/stars", locale) attr:class="learn-section__link">
                            {t_string!(i18n, learn.browse_catalog)}
                        </A>
                    </div>
                    <div class="learn-grid">
                        {stars::PAGES.iter().map(|&page| view! {
                            <LearnCard page />
                        }).collect::<Vec<_>>()}
                    </div>
                </section>

                <section class="learn-section">
                    <div class="learn-section__header">
                        <h2 class="learn-section__title">{t_string!(i18n, learn.glossary_title)}</h2>
                        <A href=localized_path("/learn/glossary", locale) attr:class="learn-section__link">
                            {t_string!(i18n, learn.browse_catalog)}
                        </A>
                    </div>
                    <div class="learn-callouts">
                        <A href=localized_path("/exoplanets", locale) attr:class="learn-callout">
                            <span class="learn-callout__title">{t_string!(i18n, learn.catalog_planets)}</span>
                            <span class="learn-callout__desc">"Search confirmed exoplanets and their discovery records."</span>
                        </A>
                        <A href=localized_path("/stellarhosts", locale) attr:class="learn-callout">
                            <span class="learn-callout__title">{t_string!(i18n, learn.catalog_stars)}</span>
                            <span class="learn-callout__desc">"Browse host stars with temperatures, distances, masses, and planet counts."</span>
                        </A>
                    </div>
                </section>
            </div>
        </div>
    }
}

#[component]
pub fn LearnMethodsPage() -> impl IntoView {
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();

    view! {
        <LearnMeta
            title="Exoplanet discovery methods"
            description="Compare how transit, radial velocity, microlensing, direct imaging, timing, and astrometry methods find exoplanets, with live catalog counts."
            path="/learn/methods"
            locale
        />

        <div class="learn-page">
            <div class="learn-page__container learn-page__container--wide">
                <header class="learn-hero">
                    <p class="learn-eyebrow">{t_string!(i18n, learn.title)}</p>
                    <h1 class="learn-hero__title">{t_string!(i18n, learn.methods_title)}</h1>
                    <p class="learn-lead">
                        "No single technique can find every kind of planet. Each discovery method measures a different effect of a planet on its host star or on background light, so each is most sensitive to a particular combination of planet mass, size, orbit, and distance."
                    </p>
                    <LearnTotals/>
                </header>

                <section class="learn-section">
                    <div class="learn-grid">
                        {methods::PAGES.iter().map(|&page| view! {
                            <LearnCard page />
                        }).collect::<Vec<_>>()}
                    </div>
                </section>

                <p class="learn-back">
                    <A href=localized_path("/learn", locale) attr:class="learn-back__link">
                        "← "
                        {t_string!(i18n, learn.back_to_learn)}
                    </A>
                </p>
            </div>
        </div>
    }
}

#[component]
pub fn LearnMethodPage() -> impl IntoView {
    let params = use_params_map();
    let slug = Memo::new(move |_| params.read().get("slug").unwrap_or_default());
    let locale = use_i18n().get_locale_untracked();

    view! {
        {move || {
            let current_slug = slug.get();
            match methods::find_page(&current_slug) {
                Some(page) => view! { <LearnArticle page locale/> }.into_any(),
                None => app_error_view(AppError::NotFound),
            }
        }}
    }
}

#[component]
pub fn LearnStarsPage() -> impl IntoView {
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();

    view! {
        <LearnMeta
            title="Stellar spectral types as planet hosts"
            description="Explore the O, B, A, F, G, K, and M main-sequence stellar types: temperature, color, mass, lifetime, and the planets known around them."
            path="/learn/stars"
            locale
        />

        <div class="learn-page">
            <div class="learn-page__container learn-page__container--wide">
                <header class="learn-hero">
                    <p class="learn-eyebrow">{t_string!(i18n, learn.title)}</p>
                    <h1 class="learn-hero__title">{t_string!(i18n, learn.stars_title)}</h1>
                    <p class="learn-lead">
                        "The spectral type of a host star sets its temperature, color, mass, and lifetime, and therefore the kind of planetary system it can host. The traditional main-sequence sequence runs from hot, massive O-type stars through B, A, F, G, and K to cool, low-mass M-type red dwarfs."
                    </p>
                    <LearnTotals/>
                </header>

                <section class="learn-section">
                    <div class="learn-grid">
                        {stars::PAGES.iter().map(|&page| view! {
                            <LearnCard page />
                        }).collect::<Vec<_>>()}
                    </div>
                </section>

                <p class="learn-back">
                    <A href=localized_path("/learn", locale) attr:class="learn-back__link">
                        "← "
                        {t_string!(i18n, learn.back_to_learn)}
                    </A>
                </p>
            </div>
        </div>
    }
}

#[component]
pub fn LearnStarPage() -> impl IntoView {
    let params = use_params_map();
    let slug = Memo::new(move |_| params.read().get("slug").unwrap_or_default());
    let locale = use_i18n().get_locale_untracked();

    view! {
        {move || {
            let current_slug = slug.get();
            match stars::find_page(&current_slug) {
                Some(page) => view! { <LearnArticle page locale/> }.into_any(),
                None => app_error_view(AppError::NotFound),
            }
        }}
    }
}

#[component]
fn LearnArticle(page: &'static LearnPage, locale: Locale) -> impl IntoView {
    let i18n = use_i18n();
    let path = page_path(page);
    let catalog_href = catalog_href(&page.catalog, locale);
    let keywords = page.keywords.join(", ");
    let back_href = match page.kind {
        LearnKind::Method => localized_path("/learn/methods", locale),
        LearnKind::Star => localized_path("/learn/stars", locale),
        LearnKind::Topic => localized_path("/learn", locale),
    };
    let back_label = match page.kind {
        LearnKind::Method => t_string!(i18n, learn.back_to_methods),
        LearnKind::Star => t_string!(i18n, learn.back_to_stars),
        LearnKind::Topic => t_string!(i18n, learn.back_to_learn),
    };
    let catalog_label = match page.catalog {
        LearnCatalog::Exoplanets { .. } => {
            t_string!(i18n, learn.catalog_planets)
        }
        LearnCatalog::StellarHosts { .. } => {
            t_string!(i18n, learn.catalog_stars)
        }
    };
    let eyebrow = match page.kind {
        LearnKind::Method => t_string!(i18n, learn.method_label),
        LearnKind::Star => t_string!(i18n, learn.star_label),
        LearnKind::Topic => t_string!(i18n, learn.topic_label),
    };

    view! {
        <LearnMeta
            title=page.title
            description=page.description
            path=path.clone()
            locale
        />
        <Meta name="keywords" content=keywords/>

        <div class="learn-page">
            <div class="learn-page__container learn-article">
                <A href=back_href attr:class="learn-back__link">
                    "← "
                    {back_label}
                </A>

                <header class="learn-hero">
                    <p class="learn-eyebrow">{eyebrow}</p>
                    <h1 class="learn-hero__title">{page.title}</h1>
                    <p class="learn-lead">{page.intro}</p>
                    <LearnPageCount page/>
                    <a href=catalog_href class="learn-catalog-link">
                        {catalog_label}
                        " →"
                    </a>
                </header>

                <div class="learn-article__body">
                    {page.sections.iter().map(|section| view! {
                        <section class="learn-article__section">
                            <h2>{section.heading}</h2>
                            {section.paragraphs.iter().map(|paragraph| view! {
                                <p>{*paragraph}</p>
                            }).collect::<Vec<_>>()}
                            {(!section.bullets.is_empty()).then(|| view! {
                                <ul class="learn-article__list">
                                    {section.bullets.iter().map(|bullet| view! {
                                        <li>{*bullet}</li>
                                    }).collect::<Vec<_>>()}
                                </ul>
                            })}
                        </section>
                    }).collect::<Vec<_>>()}
                </div>

                <RelatedPages page locale/>
            </div>
        </div>
    }
}

#[component]
fn RelatedPages(page: &'static LearnPage, locale: Locale) -> impl IntoView {
    let i18n = use_i18n();
    let heading = match page.kind {
        LearnKind::Method => t_string!(i18n, learn.related_methods).to_string(),
        LearnKind::Star => t_string!(i18n, learn.related_stars).to_string(),
        LearnKind::Topic => String::new(),
    };
    let related: Vec<&'static LearnPage> = match page.kind {
        LearnKind::Method => methods::PAGES
            .iter()
            .copied()
            .filter(|other| other.slug != page.slug)
            .collect(),
        LearnKind::Star => stars::PAGES
            .iter()
            .copied()
            .filter(|other| other.slug != page.slug)
            .collect(),
        LearnKind::Topic => Vec::new(),
    };

    if related.is_empty() {
        return view! { <div></div> }.into_any();
    }

    let aria_label = heading.clone();
    view! {
        <nav class="learn-related" aria-label=aria_label>
            <h2 class="learn-related__title">{heading}</h2>
            <div class="learn-related__links">
                {related.into_iter().map(|other| {
                    let href = localized_path(&page_path(other), locale);
                    view! {
                        <A href=href attr:class="learn-related__link">{other.title}</A>
                    }
                }).collect::<Vec<_>>()}
            </div>
        </nav>
    }.into_any()
}

#[component]
fn LearnCard(page: &'static LearnPage) -> impl IntoView {
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();
    let href = localized_path(&page_path(page), locale);
    let stats_resource =
        Resource::new(move || (), move |_| async move { get_stats().await });

    view! {
        <A href=href attr:class="learn-card">
            <h3 class="learn-card__title">{page.title}</h3>
            <p class="learn-card__body">{page.description}</p>
            <Suspense fallback=|| ()>
                {move || {
                    stats_resource
                        .get()
                        .and_then(Result::ok)
                        .and_then(|stats| short_count(page, &stats))
                        .map(|count| view! {
                            <p class="learn-card__count">{count}</p>
                        })
                }}
            </Suspense>
            <span class="learn-card__action">"Read more →"</span>
        </A>
    }
}

#[component]
pub fn LearnGlossaryPage() -> impl IntoView {
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();

    view! {
        <LearnMeta
            title="Exoplanet glossary"
            description="Definitions of transit, radial velocity, microlensing, direct imaging, pulsar timing, astrometry, AU, Earth radius, Jupiter mass, spectral type, and other exoplanet terms."
            path="/learn/glossary"
            locale
        />

        <div class="learn-page">
            <div class="learn-page__container learn-article">
                <header class="learn-hero">
                    <p class="learn-eyebrow">{t_string!(i18n, learn.title)}</p>
                    <h1 class="learn-hero__title">{t_string!(i18n, learn.glossary_title)}</h1>
                    <p class="learn-lead">
                        "Short definitions of the astronomical terms used across the Exodata catalog, discovery-method pages, and stellar-host profiles."
                    </p>
                    <LearnTotals/>
                    <a href=localized_path("/exoplanets", locale) class="learn-catalog-link">
                        {t_string!(i18n, learn.catalog_planets)}
                        " →"
                    </a>
                </header>

                <div class="learn-glossary">
                    {GLOSSARY.iter().map(|term| view! {
                        <section class="learn-glossary__term" id=term.id>
                            <h2 class="learn-glossary__name">{term.term}</h2>
                            <p class="learn-glossary__definition">{term.definition}</p>
                        </section>
                    }).collect::<Vec<_>>()}
                </div>

                <p class="learn-back">
                    <A href=localized_path("/learn", locale) attr:class="learn-back__link">
                        "← "
                        {t_string!(i18n, learn.back_to_learn)}
                    </A>
                </p>
            </div>
        </div>
    }
}
