use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};
use leptos_router::LazyRoute;
use leptos_router::components::A;
use leptos_router::lazy_route;

use crate::metadata_helpers::{
    SITE_URL, canonical_url, encode_path_segment, title_with_site,
};
use crate::{i18n::*, locale::localized_path};
// Import server function and types - #[server] macro handles client/server compilation
use crate::components::homepage_manual::HomepageManual;
use crate::components::learn::methods;
use crate::components::learn::pictograms::{
    Pictogram, PictogramIcon, method_pictogram, star_class_color,
};
use crate::components::learn::stars;
use crate::components::learn::worlds::WorldCards;
use crate::components::learn::{
    GLOSSARY, method_path, short_count, star_host_count, star_path,
};
use crate::server::functions::{DataStats, get_stats};
use crate::structured_data::{StructuredData, website_schema};

// --- Lazy Route ---

#[derive(Clone)]
pub struct OverviewLazy;

#[lazy_route]
impl LazyRoute for OverviewLazy {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! { <OverviewPage/> }.into_any()
    }
}

#[component]
pub fn OverviewPage() -> impl IntoView {
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();
    let canonical_path = localized_path("/", locale);
    // Create a resource that calls the server function
    let stats_resource =
        Resource::new(move || (), move |_| async move { get_stats().await });

    view! {
        <Title text=title_with_site(t_string!(i18n, home.title))/>
        <Meta name="description" content=t_string!(i18n, home.description)/>
        <Link rel="canonical" href=canonical_url(&canonical_path)/>
        <Link rel="alternate" hreflang="en" href=format!("{SITE_URL}/")/>
        <Link rel="alternate" hreflang="zh-CN" href=format!("{SITE_URL}/zh-CN")/>
        <Link rel="alternate" hreflang="ja" href=format!("{SITE_URL}/ja")/>
        <Link rel="alternate" hreflang="x-default" href=format!("{SITE_URL}/")/>
        <StructuredData value=website_schema()/>
        <div class="min-h-screen">
            <section class="home-hero">
                <OrbitFigure/>
                <Suspense fallback=|| ()>
                    {move || {
                        stats_resource.get().and_then(Result::ok).map(|stats| {
                            let text = data_stream_text(&stats);
                            view! {
                                <div class="data-stream" aria-hidden="true">
                                    // Two identical blocks: scrolling by -50% loops seamlessly.
                                    <div class="data-stream__inner">
                                        <p>{text.clone()}</p>
                                        <p>{text}</p>
                                    </div>
                                </div>
                            }
                        })
                    }}
                </Suspense>

                <div class="home-hero__container home-hero__content">
                    <div class="home-hero__body">
                        <span class="home-hero__badge">{t!(i18n, home.hero_badge)}</span>
                        <h1
                            class="home-hero__title"
                            data-text=t_string!(i18n, home.hero_title)
                        >
                            {t!(i18n, home.hero_title)}
                        </h1>
                        <a
                            href="#mcp-exoplanet-data"
                            class="home-hero__subtitle"
                        >
                            {t!(i18n, home.hero_subtitle)}
                        </a>
                        <p class="home-hero__pipeline">
                            <span class="sr-only">{HERO_PIPELINE}</span>
                            <span
                                class="typewriter"
                                style=format!("--chars: {}", HERO_PIPELINE.chars().count())
                                aria-hidden="true"
                            >
                                {HERO_PIPELINE}
                            </span>
                        </p>
                    </div>
                </div>
            </section>

            // Main content
            <div class="container mx-auto px-4 pb-6">
                <Suspense
                    fallback=move || {
                        view! {
                            <div class="flex flex-col justify-center items-center py-20">
                                <div class="relative">
                                    <div class="home-loading__spinner"></div>
                                    <div class="home-loading__icon">
                                        "🪐"
                                    </div>
                                </div>
                                <span class="mt-6 text-lg text-gray-300 animate-pulse">
                                    {t!(i18n, home.loading)}
                                </span>
                            </div>
                        }
                    }
                >
                    {move || {
                        stats_resource.get().map(|result| match result {
                            Ok(stats) => leptos::either::Either::Left(view! {
                                <div class="space-y-6">
                                    <div class="space-y-10">
                                        <StatsOverview stats=stats.clone()/>
                                        <RecentPlanetsTape stats=stats.clone()/>
                                        <DetailedStats stats=stats.clone()/>
                                        <HomeScienceBlocks stats=stats/>
                                    </div>
                                    <HomepageManual/>
                                </div>
                            }),
                            Err(err) => {
                                let error_msg = format!("{}: {err}", t_string!(i18n, home.error_loading));
                                leptos::either::Either::Right(view! {
                                    <div class="home-error">
                                        <div class="flex items-center gap-3">
                                            <span class="text-2xl">"⚠️"</span>
                                            <div>
                                                <h3 class="font-semibold text-lg">{t!(i18n, home.connection_error)}</h3>
                                                <p class="text-sm text-red-200">{error_msg}</p>
                                            </div>
                                        </div>
                                    </div>
                                })
                            }
                        })
                    }}
                </Suspense>
            </div>
        </div>
    }
}

/// Surface names, identical in every locale.
const HERO_PIPELINE: &str = "web · rest · mcp · cli";

/// Orbit radius (share of figure size), period, inclination, start phase.
const ORBITS: [(f32, u32, i32, u32); 4] = [
    (0.3, 14, 6, 40),
    (0.5, 26, -10, 160),
    (0.7, 44, 14, 260),
    (0.92, 70, -4, 330),
];

/// Decorative star with inclined orbits, styled in `style/components/backdrop.css`.
#[component]
fn OrbitFigure() -> impl IntoView {
    view! {
        <div class="orbits" aria-hidden="true">
            <div class="orbits__body">
                <i class="orbits__star"></i>
                {ORBITS
                    .iter()
                    .map(|&(r, period, inc, phase)| {
                        // A negative delay starts each planet at its own phase.
                        let delay = period as f32 * phase as f32 / 360.0;
                        let style = format!(
                            "--r: {r}; --t: {period}s; --inc: {inc}deg; --orbit-phase: {phase}deg; animation-delay: -{delay:.1}s"
                        );
                        view! {
                            <i class="orbits__ring" style=style>
                                <i class="orbits__planet"></i>
                            </i>
                        }
                    })
                    .collect::<Vec<_>>()}
            </div>
        </div>
    }
}

/// Raw catalog counts as `label=count` tokens for the hero data stream.
fn data_stream_text(stats: &DataStats) -> String {
    [
        &stats.discovery_methods,
        &stats.discovery_years,
        &stats.stellar_classes,
        &stats.orbital_period_buckets,
        &stats.planet_size_categories,
    ]
    .into_iter()
    .flatten()
    .map(|(label, count)| {
        let key = label.to_lowercase().replace(' ', "_");
        format!("{key}={count}")
    })
    .collect::<Vec<_>>()
    .join("  ")
}

#[component]
fn StatsOverview(stats: DataStats) -> impl IntoView {
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();
    view! {
        <div class="reveal stat-tile-grid">
            <A
                href=localized_path("/stellarhosts", locale)
                attr:class="stat-tile-item stat-tile-link"
            >
            <StatCard
                title=t_string!(i18n, home.stellar_systems)
                value=stats.stellarhosts_total.to_string()
                icon="⭐"
                subtitle=t_string!(i18n, home.host_stars_catalogued)
                gradient="from-blue-600 to-cyan-500"
            />
            </A>
            <A
                href=localized_path("/exoplanets", locale)
                attr:class="stat-tile-item stat-tile-link"
            >
            <StatCard
                title=t_string!(i18n, home.exoplanets)
                value=stats.exoplanets_total.to_string()
                icon="🪐"
                subtitle=t_string!(i18n, home.distinct_planets)
                gradient="from-purple-600 to-pink-500"
            />
            </A>
            <div class="stat-tile-item">
                <StatCard
                    title=t_string!(i18n, home.average_temperature)
                    value=format!("{:.0} K", stats.avg_stellar_temp)
                    icon="🌡️"
                    subtitle=t_string!(i18n, home.mean_temperature)
                    gradient="from-orange-600 to-red-500"
                />
            </div>
            <div class="stat-tile-item">
                <StatCard
                    title=t_string!(i18n, home.average_distance)
                    value=format!("{:.1} pc", stats.avg_stellar_distance)
                    icon="📏"
                    subtitle=t_string!(i18n, home.mean_distance)
                    gradient="from-green-600 to-emerald-500"
                />
            </div>
        </div>
    }
}

#[component]
fn RecentPlanetsTape(stats: DataStats) -> impl IntoView {
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();
    let refresh_date = stats.data_updated.clone().unwrap_or_else(|| {
        td_string!(locale, home.data_refresh_unknown).to_string()
    });
    let items: Vec<(String, String, String)> = stats
        .recent_planets
        .iter()
        .map(|(name, updated)| {
            let encoded = encode_path_segment(name);
            let href = localized_path(&format!("/exoplanets/{encoded}"), locale);
            (href, name.clone(), updated.clone())
        })
        .collect();

    view! {
        <section
            class="recent-tape"
            aria-labelledby="recent-planets-title"
        >
            <div class="recent-tape__head">
                <span class="recent-tape__live" aria-hidden="true"></span>
                <h2 id="recent-planets-title" class="recent-tape__title">
                    {t!(i18n, home.recent_activity_title)}
                </h2>
                <span class="recent-tape__refresh">
                    {t!(i18n, home.data_refreshed, date = refresh_date)}
                </span>
            </div>
            <div class="recent-tape__viewport">
                <div class="recent-tape__track">
                    <div class="recent-tape__group">
                        {items
                            .clone()
                            .into_iter()
                            .map(recent_planet_item)
                            .collect::<Vec<_>>()}
                    </div>
                    <div class="recent-tape__group" aria-hidden="true">
                        {items
                            .into_iter()
                            .map(recent_planet_item)
                            .collect::<Vec<_>>()}
                    </div>
                </div>
            </div>
        </section>
    }
}

fn recent_planet_item(
    (href, name, updated): (String, String, String),
) -> impl IntoView {
    view! {
        <a href=href class="recent-tape__item">
            <span class="recent-tape__name">{name}</span>
            <span class="recent-tape__date">{updated}</span>
        </a>
    }
}

const CONCEPT_CARDS: [(&str, &str); 4] = [
    (
        "Star",
        "Every known planet orbits a star, from cool red dwarfs to hot blue giants.",
    ),
    (
        "Orbit",
        "Gravity sets the path: close-in planets race around in days, distant giants take millennia.",
    ),
    (
        "Transit dip",
        "When a planet crosses its star's face, it blocks a tiny, recurring slice of light.",
    ),
    (
        "Wobble",
        "A planet's pull makes its host star move in a small mirror-image orbit.",
    ),
];

#[component]
fn HomeBlock(
    id: &'static str,
    #[prop(into)] title: String,
    #[prop(into)] body: String,
    #[prop(into)] more_href: String,
    #[prop(into)] more_label: String,
    cards_class: &'static str,
    children: Children,
) -> impl IntoView {
    let heading_id = format!("{id}-title");
    let labelled_by = heading_id.clone();
    let cards_class = format!("home-block__cards {cards_class}");
    view! {
        <section class="home-block reveal" aria-labelledby=labelled_by>
            <div class="home-block__head">
                <div class="home-block__copy">
                    <h2 id=heading_id class="home-block__title">{title}</h2>
                    <p class="home-block__body">{body}</p>
                </div>
                <A href=more_href attr:class="home-block__more">
                    {more_label}
                    " →"
                </A>
            </div>
            <div class=cards_class>{children()}</div>
        </section>
    }
}

#[component]
fn HomeScienceBlocks(stats: DataStats) -> impl IntoView {
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();
    let concept_cards = CONCEPT_CARDS
        .into_iter()
        .map(|(label, line)| {
            view! {
                <div class="home-card home-card--concept">
                    <div class="home-card__fact">
                        <span class="home-card__bullet" aria-hidden="true">
                            "•"
                        </span>
                        <h3 class="home-card__title">{label}</h3>
                    </div>
                    <p class="home-card__line">{line}</p>
                </div>
            }
        })
        .collect::<Vec<_>>();
    let method_cards = methods::PAGES
        .iter()
        .map(|page| {
            let href = localized_path(&method_path(page.slug), locale);
            let count = short_count(page, &stats).unwrap_or_default();
            let kind = method_pictogram(page.slug);
            view! {
                <A href=href attr:class="home-card home-card--method">
                    <div class="home-card__art">
                        <PictogramIcon kind/>
                    </div>
                    <span class="home-card__title">{page.title}</span>
                    <span class="home-card__meta">{count}</span>
                </A>
            }
        })
        .collect::<Vec<_>>();
    let star_cards = stars::PAGES
        .iter()
        .filter_map(|page| {
            let class = stars::class_letter(page.slug);
            let count = star_host_count(&stats, class);
            if count == 0 {
                return None;
            }
            let href = localized_path(&star_path(page.slug), locale);
            let temperature = stars::temperature_range(page.slug);
            let count_label = if count == 1 {
                "1 host star".to_string()
            } else {
                format!("{count} host stars")
            };
            Some(view! {
                <A href=href attr:class="home-card home-card--star">
                    <span
                        class="star-swatch"
                        style=format!("--star-color: {};", star_class_color(class))
                        aria-hidden="true"
                    ></span>
                    <span class="home-card__letter">{class}</span>
                    <span class="home-card__meta">{temperature}</span>
                    <span class="home-card__meta home-card__meta--muted">
                        {count_label}
                    </span>
                </A>
            })
        })
        .collect::<Vec<_>>();
    let world_highlights = stats.worlds;
    let glossary_chips = GLOSSARY
        .iter()
        .take(8)
        .map(|term| {
            let href = format!(
                "{}#{}",
                localized_path("/learn/glossary", locale),
                term.id
            );
            view! {
                <A href=href attr:class="glossary-chip">
                    {term.term}
                </A>
            }
        })
        .collect::<Vec<_>>();
    let data_links = [
        (
            td_string!(locale, home.access_website_title),
            td_string!(locale, home.access_website_desc),
            localized_path("/docs", locale),
            Pictogram::Web,
        ),
        (
            td_string!(locale, home.access_api_title),
            td_string!(locale, home.access_api_desc),
            localized_path("/docs/api", locale),
            Pictogram::RestApi,
        ),
        (
            td_string!(locale, home.access_mcp_title),
            td_string!(locale, home.access_mcp_desc),
            localized_path("/docs/mcp", locale),
            Pictogram::Mcp,
        ),
        (
            td_string!(locale, home.access_cli_title),
            td_string!(locale, home.access_cli_desc),
            localized_path("/docs/cli", locale),
            Pictogram::Cli,
        ),
    ];

    view! {
        <div class="home-blocks">
            <HomeBlock
                id="home-learn"
                title=t_string!(i18n, learn.home_exoplanets_title)
                body=t_string!(i18n, learn.home_exoplanets_body)
                more_href=localized_path("/learn", locale)
                more_label=t_string!(i18n, learn.home_more)
                cards_class="home-block__cards--four"
            >
                {concept_cards}
            </HomeBlock>

            <HomeBlock
                id="home-methods"
                title=t_string!(i18n, learn.home_methods_title)
                body=t_string!(i18n, learn.home_methods_body)
                more_href=localized_path("/learn/methods", locale)
                more_label=t_string!(i18n, learn.home_more)
                cards_class="home-block__cards--three"
            >
                {method_cards}
            </HomeBlock>

            <HomeBlock
                id="home-stars"
                title=t_string!(i18n, learn.home_stars_title)
                body=t_string!(i18n, learn.home_stars_body)
                more_href=localized_path("/learn/stars", locale)
                more_label=t_string!(i18n, learn.home_more)
                cards_class="home-block__cards--seven"
            >
                {star_cards}
            </HomeBlock>

            <HomeBlock
                id="home-worlds"
                title=t_string!(i18n, learn.home_worlds_title)
                body=t_string!(i18n, learn.home_worlds_body)
                more_href=localized_path("/learn/worlds", locale)
                more_label=t_string!(i18n, learn.home_more)
                cards_class="home-block__cards--three"
            >
                <WorldCards highlights=world_highlights sentence=false/>
            </HomeBlock>

            <HomeBlock
                id="home-glossary"
                title=t_string!(i18n, learn.home_glossary_title)
                body=t_string!(i18n, learn.home_glossary_body)
                more_href=localized_path("/learn/glossary", locale)
                more_label=t_string!(i18n, learn.home_more)
                cards_class="home-block__cards--chips"
            >
                {glossary_chips}
            </HomeBlock>

            <HomeBlock
                id="home-data"
                title=t_string!(i18n, learn.home_data_title)
                body=t_string!(i18n, learn.home_data_body)
                more_href=localized_path("/docs", locale)
                more_label=t_string!(i18n, learn.home_more)
                cards_class="home-block__cards--four"
            >
                {data_links
                    .into_iter()
                    .map(|(label, description, href, kind)| {
                        view! {
                            <A href=href attr:class="home-card home-card--data">
                                <div class="home-card__art">
                                    <PictogramIcon kind/>
                                </div>
                                <span class="home-card__title">{label}</span>
                                <span class="home-card__line">{description}</span>
                            </A>
                        }
                    })
                    .collect::<Vec<_>>()}
            </HomeBlock>
        </div>
    }
}

#[component]
fn DetailedStats(stats: DataStats) -> impl IntoView {
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();
    let planet_size_categories =
        localized_overview_labels(stats.planet_size_categories, locale);
    let orbital_period_buckets =
        localized_overview_labels(stats.orbital_period_buckets, locale);
    let stellar_classes = stellar_class_labels(
        top_stellar_classes(stats.stellar_classes, 5),
        locale,
    );
    let discovery_methods =
        localized_overview_labels(stats.discovery_methods, locale);
    let planet_temperature_bands =
        localized_overview_labels(stats.planet_temperature_bands, locale);
    let detection_sources =
        localized_overview_labels(stats.detection_sources, locale);
    view! {
        <div class="space-y-6">
            <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 items-stretch">
                <StatSection
                    title=t_string!(i18n, home.planet_classifications)
                    subtitle=t_string!(i18n, home.planet_classifications_subtitle)
                    icon="🌍"
                    items=planet_size_categories
                />
                <StatSection
                    title=t_string!(i18n, home.orbital_periods)
                    subtitle=t_string!(i18n, home.orbital_periods_subtitle)
                    icon="🌀"
                    items=orbital_period_buckets
                />
            </div>
            <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 items-stretch">
                <StatSection
                    title=t_string!(i18n, home.planet_mass_distribution)
                    subtitle=t_string!(i18n, home.planet_mass_distribution_subtitle)
                    icon="⚖️"
                    items=stats.planet_mass_bands
                />
                <StatSection
                    title=t_string!(i18n, home.stellar_classes)
                    subtitle=t_string!(i18n, home.stellar_classes_subtitle)
                    icon="✨"
                    items=stellar_classes
                />
            </div>
            <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 items-stretch">
                <StatSection
                    title=t_string!(i18n, home.discovery_methods)
                    subtitle=t_string!(i18n, home.discovery_methods_subtitle)
                    icon="🔭"
                    items=discovery_methods
                />
                <StatSection
                    title=t_string!(i18n, home.discovery_years)
                    subtitle=t_string!(i18n, home.discovery_years_subtitle)
                    icon="📅"
                    items=stats.discovery_years
                />
            </div>
            <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 items-stretch">
                <StatSection
                    title=t_string!(i18n, home.temperature_bands)
                    subtitle=t_string!(i18n, home.temperature_bands_subtitle)
                    icon="🌡️"
                    items=planet_temperature_bands
                />
                <StatSection
                    title=t_string!(i18n, home.detection_sources)
                    subtitle=t_string!(i18n, home.detection_sources_subtitle)
                    icon="🛰️"
                    items=detection_sources
                />
            </div>
        </div>
    }
}

fn localized_overview_labels(
    items: Vec<(String, usize)>,
    locale: Locale,
) -> Vec<(String, usize)> {
    items
        .into_iter()
        .map(|(label, count)| {
            let localized = match label.as_str() {
                "Sub-Earth (< 1 R⊕)" => {
                    Some(td_string!(locale, home.planet_size_sub_earth))
                }
                "Earth-like (1-1.5 R⊕)" => {
                    Some(td_string!(locale, home.planet_size_earth_like))
                }
                "Super-Earth (1.5-2.5 R⊕)" => {
                    Some(td_string!(locale, home.planet_size_super_earth))
                }
                "Neptune-like (2.5-4 R⊕)" => {
                    Some(td_string!(locale, home.planet_size_neptune_like))
                }
                "Jupiter-like (> 4 R⊕)" => {
                    Some(td_string!(locale, home.planet_size_jupiter_like))
                }
                "< 1 day" => {
                    Some(td_string!(locale, home.orbital_period_under_one_day))
                }
                "1-10 days" => {
                    Some(td_string!(locale, home.orbital_period_one_to_ten_days))
                }
                "10-100 days" => Some(td_string!(
                    locale,
                    home.orbital_period_ten_to_hundred_days
                )),
                "100-1000 days" => Some(td_string!(
                    locale,
                    home.orbital_period_hundred_to_thousand_days
                )),
                "> 1000 days" => Some(td_string!(
                    locale,
                    home.orbital_period_over_thousand_days
                )),
                "Ultra-hot (> 1500 K)" => {
                    Some(td_string!(locale, home.temperature_ultra_hot))
                }
                "Very hot (1000-1500 K)" => {
                    Some(td_string!(locale, home.temperature_very_hot))
                }
                "Hot (700-1000 K)" => {
                    Some(td_string!(locale, home.temperature_hot))
                }
                "Warm (500-700 K)" => {
                    Some(td_string!(locale, home.temperature_warm))
                }
                "Mild (350-500 K)" => {
                    Some(td_string!(locale, home.temperature_mild))
                }
                "Temperate (200-350 K)" => {
                    Some(td_string!(locale, home.temperature_temperate))
                }
                "Cold (< 200 K)" => {
                    Some(td_string!(locale, home.temperature_cold))
                }
                "Astrometry" => {
                    Some(td_string!(locale, home.discovery_method_astrometry))
                }
                "Disk Kinematics" => Some(td_string!(
                    locale,
                    home.discovery_method_disk_kinematics
                )),
                "Eclipse Timing Variations" => {
                    Some(td_string!(locale, home.discovery_method_eclipse_timing))
                }
                "Imaging" => {
                    Some(td_string!(locale, home.discovery_method_imaging))
                }
                "Microlensing" => {
                    Some(td_string!(locale, home.discovery_method_microlensing))
                }
                "Orbital Brightness Modulation" => Some(td_string!(
                    locale,
                    home.discovery_method_orbital_brightness
                )),
                "Pulsar Timing" => {
                    Some(td_string!(locale, home.discovery_method_pulsar_timing))
                }
                "Pulsation Timing Variations" => Some(td_string!(
                    locale,
                    home.discovery_method_pulsation_timing
                )),
                "Radial Velocity" => Some(td_string!(
                    locale,
                    home.discovery_method_radial_velocity
                )),
                "Transit" => {
                    Some(td_string!(locale, home.discovery_method_transit))
                }
                "Transit Timing Variations" => {
                    Some(td_string!(locale, home.discovery_method_transit_timing))
                }
                "Other" => Some(td_string!(locale, home.other)),
                _ => None,
            };

            (localized.map(str::to_string).unwrap_or(label), count)
        })
        .collect()
}

fn top_stellar_classes(
    classes: Vec<(String, usize)>,
    limit: usize,
) -> Vec<(String, usize)> {
    let mut ranked: Vec<(usize, (String, usize))> = classes
        .into_iter()
        .enumerate()
        .filter(|(_, (_, count))| *count > 0)
        .collect();
    ranked.sort_by(|(a_idx, (_, a_count)), (b_idx, (_, b_count))| {
        b_count.cmp(a_count).then_with(|| a_idx.cmp(b_idx))
    });
    ranked.truncate(limit);
    ranked.sort_by_key(|(idx, _)| *idx);
    ranked.into_iter().map(|(_, item)| item).collect()
}

fn stellar_class_labels(
    classes: Vec<(String, usize)>,
    locale: Locale,
) -> Vec<(String, usize)> {
    classes
        .into_iter()
        .map(|(class, count)| {
            let description = match class.as_str() {
                "O" => Some(td_string!(locale, home.stellar_class_o)),
                "B" => Some(td_string!(locale, home.stellar_class_b)),
                "A" => Some(td_string!(locale, home.stellar_class_a)),
                "F" => Some(td_string!(locale, home.stellar_class_f)),
                "G" => Some(td_string!(locale, home.stellar_class_g)),
                "K" => Some(td_string!(locale, home.stellar_class_k)),
                "M" => Some(td_string!(locale, home.stellar_class_m)),
                _ => None,
            };
            let label = description
                .map(|description| format!("{class} — {description}"))
                .unwrap_or(class);

            (label, count)
        })
        .collect()
}

#[component]
fn StatCard(
    title: &'static str,
    value: String,
    icon: &'static str,
    subtitle: &'static str,
    gradient: &'static str,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="group stat-tile">
            // Gradient overlay
            <div class=format!("stat-tile__glow bg-gradient-to-br {}", gradient)></div>

            <div class="stat-tile__content">
                <div class="stat-tile__top">
                    <span class="stat-tile__icon">{icon}</span>
                    <span class=format!("stat-tile__live bg-gradient-to-r {}", gradient)>
                        {t!(i18n, home.live)}
                    </span>
                </div>

                <h3 class="stat-tile__label">{title}</h3>

                <div class="stat-tile__value tabular-nums">{value}</div>

                <p class="stat-tile__unit">{subtitle}</p>
            </div>
        </div>
    }
}

#[component]
fn StatSection(
    title: &'static str,
    subtitle: &'static str,
    icon: &'static str,
    items: Vec<(String, usize)>,
) -> impl IntoView {
    // Calculate total for percentages
    let total: usize = items.iter().map(|(_, count)| count).sum();

    view! {
        <div class="reveal stat-section">
            <div class="stat-section__header">
                <span class="stat-section__icon">{icon}</span>
                <div>
                    <h3 class="stat-section__title">{title}</h3>
                    <p class="stat-section__subtitle">{subtitle}</p>
                </div>
            </div>

            <div class="stat-section__list">
                {items.into_iter().enumerate().map(|(idx, (name, count))| {
                    let percentage = if total > 0 {
                        count as f64 / total as f64 * 100.0
                    } else {
                        0.0
                    };

                    let bar_color = match idx % 6 {
                        0 => "bg-blue-500",
                        1 => "bg-purple-500",
                        2 => "bg-pink-500",
                        3 => "bg-orange-500",
                        4 => "bg-green-500",
                        _ => "bg-cyan-500",
                    };

                    view! {
                        <div class="group stat-row">
                            <div class="stat-row__header">
                                <span class="stat-row__label">{name}</span>
                                <div class="stat-row__values">
                                    <span class="stat-row__percent">
                                        {format!("{:.1}%", percentage)}
                                    </span>
                                    <span class="stat-row__count">
                                        {count.to_string()}
                                    </span>
                                </div>
                            </div>
                            <div class="stat-row__track">
                                <div
                                    class=format!("stat-row__bar {}", bar_color)
                                    style=format!("width: {}%", percentage)
                                ></div>
                            </div>
                        </div>
                    }
                }).collect::<Vec<_>>()}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::{
        data_stream_text, localized_overview_labels, stellar_class_labels,
        top_stellar_classes,
    };
    use crate::i18n::Locale;
    use crate::server::functions::DataStats;

    #[test]
    fn data_stream_text_formats_catalog_counts_as_tokens() {
        let stats = DataStats {
            stellarhosts_total: 0,
            exoplanets_total: 0,
            avg_stellar_temp: 0.0,
            avg_stellar_distance: 0.0,
            discovery_methods: vec![("Radial Velocity".to_string(), 3)],
            planet_size_categories: vec![],
            planet_mass_bands: vec![("ignored".to_string(), 9)],
            stellar_classes: vec![("G".to_string(), 2)],
            planet_temperature_bands: vec![],
            detection_sources: vec![],
            discovery_years: vec![("1995".to_string(), 1)],
            orbital_period_buckets: vec![],
            data_updated: None,
            recent_planets: vec![],
            worlds: vec![],
        };

        assert_eq!(data_stream_text(&stats), "radial_velocity=3  1995=1  g=2");
    }

    #[test]
    fn stellar_class_labels_localize_standard_classes_and_preserve_counts() {
        let classes = vec![("G".to_string(), 3), ("M".to_string(), 2)];

        assert_eq!(
            stellar_class_labels(classes.clone(), Locale::en),
            vec![
                ("G — yellow dwarf (Sun-like)".to_string(), 3),
                ("M — red dwarf".to_string(), 2),
            ]
        );
        assert_eq!(
            stellar_class_labels(classes.clone(), Locale::zh_CN),
            vec![
                ("G — 黄矮星（类似太阳）".to_string(), 3),
                ("M — 红矮星".to_string(), 2),
            ]
        );
        assert_eq!(
            stellar_class_labels(classes, Locale::ja),
            vec![
                ("G — 黄色矮星（太陽型）".to_string(), 3),
                ("M — 赤色矮星".to_string(), 2),
            ]
        );
    }

    #[test]
    fn stellar_class_labels_preserve_unknown_classes() {
        assert_eq!(
            stellar_class_labels(vec![("W".to_string(), 1)], Locale::en),
            vec![("W".to_string(), 1)]
        );
    }

    #[test]
    fn top_stellar_classes_keeps_five_largest_in_original_order() {
        let classes = vec![
            ("O".to_string(), 0),
            ("B".to_string(), 1),
            ("A".to_string(), 4),
            ("F".to_string(), 5),
            ("G".to_string(), 6),
            ("K".to_string(), 7),
            ("M".to_string(), 8),
        ];

        assert_eq!(
            top_stellar_classes(classes, 5),
            vec![
                ("A".to_string(), 4),
                ("F".to_string(), 5),
                ("G".to_string(), 6),
                ("K".to_string(), 7),
                ("M".to_string(), 8),
            ]
        );
    }

    #[test]
    fn overview_labels_localize_categories_and_preserve_unknown_values() {
        let labels = vec![
            ("Super-Earth (1.5-2.5 R⊕)".to_string(), 6),
            ("1-10 days".to_string(), 5),
            ("Transit".to_string(), 4),
            ("Radial Velocity".to_string(), 3),
            ("Ultra-hot (> 1500 K)".to_string(), 2),
            ("Kepler".to_string(), 1),
        ];

        assert_eq!(
            localized_overview_labels(labels.clone(), Locale::zh_CN),
            vec![
                ("超级地球（1.5-2.5 R⊕）".to_string(), 6),
                ("1-10 天".to_string(), 5),
                ("凌日法".to_string(), 4),
                ("径向速度法".to_string(), 3),
                ("超高温（> 1500 K）".to_string(), 2),
                ("Kepler".to_string(), 1),
            ]
        );
        assert_eq!(
            localized_overview_labels(labels, Locale::ja),
            vec![
                ("スーパーアース（1.5-2.5 R⊕）".to_string(), 6),
                ("1-10日".to_string(), 5),
                ("トランジット法".to_string(), 4),
                ("視線速度法".to_string(), 3),
                ("超高温（> 1500 K）".to_string(), 2),
                ("Kepler".to_string(), 1),
            ]
        );
    }
}
