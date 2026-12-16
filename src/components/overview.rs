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
                                    <div class="animate-spin rounded-full h-20 w-20 border-t-4 border-b-4 border-purple-500"></div>
                                    <div class="absolute top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 text-4xl">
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
                                        <HomeProjectText stats=stats/>
                                    </div>
                                    <HomepageManual/>
                                </div>
                            }),
                            Err(err) => {
                                let error_msg = format!("{}: {err}", t_string!(i18n, home.error_loading));
                                leptos::either::Either::Right(view! {
                                    <div class="max-w-2xl mx-auto mt-10 bg-red-900/50 border-2 border-red-500 text-red-100 px-6 py-4 rounded-xl backdrop-blur-sm">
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

#[component]
fn HomeProjectText(stats: DataStats) -> impl IntoView {
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();
    let refresh_date = stats.data_updated.clone().unwrap_or_else(|| {
        td_string!(locale, home.data_refresh_unknown).to_string()
    });
    let planets = stats.exoplanets_total;
    let hosts = stats.stellarhosts_total;
    let access_links = [
        (
            td_string!(locale, home.access_website_title),
            td_string!(locale, home.access_website_desc),
            localized_path("/docs", locale),
        ),
        (
            td_string!(locale, home.access_api_title),
            td_string!(locale, home.access_api_desc),
            localized_path("/docs/api", locale),
        ),
        (
            td_string!(locale, home.access_mcp_title),
            td_string!(locale, home.access_mcp_desc),
            localized_path("/docs/mcp", locale),
        ),
        (
            td_string!(locale, home.access_cli_title),
            td_string!(locale, home.access_cli_desc),
            localized_path("/docs/cli", locale),
        ),
        (
            td_string!(locale, home.access_exports_title),
            td_string!(locale, home.access_exports_desc),
            localized_path("/docs/api#detail-page-exports", locale),
        ),
    ];

    view! {
        <div class="home-sections">
            <section
                class="home-section reveal"
                aria-labelledby="home-about-title"
            >
                <span class="home-section__index" aria-hidden="true">"01"</span>
                <h2 id="home-about-title" class="home-section__title">
                    {t!(i18n, home.about_title)}
                </h2>
                <p class="home-section__body">
                    {t!(i18n, home.about_body, planets = planets, hosts = hosts)}
                </p>
            </section>
            <section
                class="home-section reveal"
                aria-labelledby="home-data-source-title"
            >
                <span class="home-section__index" aria-hidden="true">"02"</span>
                <h2 id="home-data-source-title" class="home-section__title">
                    {t!(i18n, home.data_source_title)}
                </h2>
                <p class="home-section__body">
                    {t!(i18n, home.data_source_body)}
                </p>
                <p class="home-section__meta">
                    {t!(i18n, home.data_refreshed, date = refresh_date)}
                </p>
            </section>
            <section
                class="home-section reveal"
                aria-labelledby="home-access-title"
            >
                <span class="home-section__index" aria-hidden="true">"03"</span>
                <h2 id="home-access-title" class="home-section__title">
                    {t!(i18n, home.access_title)}
                </h2>
                <p class="home-section__body">
                    {t!(i18n, home.access_intro)}
                </p>
                <ul class="home-access-list">
                    {access_links
                        .into_iter()
                        .map(|(label, description, href)| {
                            view! {
                                <li>
                                    <a href=href class="home-access-link">
                                        <span class="home-access-link__label">{label}</span>
                                        <span class="home-access-link__desc">{description}</span>
                                    </a>
                                </li>
                            }
                        })
                        .collect::<Vec<_>>()}
                </ul>
            </section>
            <section
                class="home-section reveal"
                aria-labelledby="home-independence-title"
            >
                <span class="home-section__index" aria-hidden="true">"04"</span>
                <h2 id="home-independence-title" class="home-section__title">
                    {t!(i18n, home.independence_title)}
                </h2>
                <p class="home-section__body">
                    {t!(i18n, home.independence_body)}
                </p>
            </section>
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
    let stellar_classes = stellar_class_labels(stats.stellar_classes, locale);
    let discovery_methods =
        localized_overview_labels(stats.discovery_methods, locale);
    let planet_temperature_bands =
        localized_overview_labels(stats.planet_temperature_bands, locale);
    let detection_sources =
        localized_overview_labels(stats.detection_sources, locale);
    view! {
        <div class="space-y-6">
            <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 items-start">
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
            <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 items-start">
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
            <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 items-start">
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
            <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 items-start">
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
