use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};
use leptos_router::LazyRoute;
use leptos_router::components::A;
use leptos_router::lazy_route;

use super::earth_like_results::EarthLikeResultsTable;
use crate::components::charts::scatter::{
    Axis, Band, Callout, ScatterChart, ScatterChartSpec, ScatterPoint,
};
use crate::components::social_meta::SocialMeta;
use crate::components::tabs::{TabPanel, Tabs};
use crate::metadata_helpers::{canonical_url, title_with_site};
use crate::server::functions::earth_like_planets::{
    EarthLikePlanet, EarthLikePlanetsData, PLANETS_QUERY, get_earth_like_planets,
};
use crate::structured_data::{StructuredData, insight_dataset_schema};

pub const EARTH_LIKE_PLANETS_PATH: &str = "/insights/earth-like-planets";
const PAGE_TITLE: &str = "Earth-like planets around Sun-like stars";
const PAGE_DESCRIPTION: &str = "Earth-sized planets around Sun-like stars with a measured mass and a rocky density, plotted by mass and radius around Earth.";
/// Rocky density range in g/cm³ (mirrors the SQL filter).
const ROCKY_DENSITY: (f64, f64) = (4.0, 8.0);

/// Earth-like (rock and iron) composition: R ≈ M^0.27 in Earth units.
const EARTH_LIKE_EXPONENT: f64 = 0.27;

const MASS_AXIS: Axis = Axis {
    label: "Planet mass (M⊕)",
    min: 0.1,
    max: 10.0,
    log: true,
    ticks: &[0.1, 0.3, 1.0, 3.0, 10.0],
    tick_suffix: "",
};
const RADIUS_AXIS: Axis = Axis {
    label: "Planet radius (R⊕)",
    min: 0.5,
    max: 2.0,
    log: true,
    ticks: &[0.5, 0.7, 1.0, 1.4, 2.0],
    tick_suffix: "",
};
const LIGHT_AXIS: Axis = Axis {
    label: "Stellar flux received (× Earth)",
    min: 0.1,
    max: 10_000.0,
    log: true,
    ticks: &[0.1, 1.0, 10.0, 100.0, 1_000.0, 10_000.0],
    tick_suffix: "×",
};
const DENSITY_AXIS: Axis = Axis {
    label: "Density (g/cm³)",
    min: 0.0,
    max: 10.0,
    log: false,
    ticks: &[0.0, 2.0, 4.0, 6.0, 8.0, 10.0],
    tick_suffix: "",
};
const ORBIT_AXIS: Axis = Axis {
    label: "Orbital distance (AU)",
    min: 0.005,
    max: 2.0,
    log: true,
    ticks: &[0.01, 0.03, 0.1, 0.3, 1.0],
    tick_suffix: "",
};
const STAR_AXIS: Axis = Axis {
    label: "Host star (K)",
    min: 5_200.0,
    max: 6_400.0,
    log: false,
    ticks: &[5_200.0, 5_500.0, 5_800.0, 6_100.0, 6_400.0],
    tick_suffix: "",
};

/// Nearest to Earth in log mass–radius space.
fn closest_to_earth(planets: &[EarthLikePlanet]) -> Option<&EarthLikePlanet> {
    let distance = |planet: &EarthLikePlanet| {
        planet.planet_mass.ln().hypot(planet.planet_radius.ln())
    };
    planets
        .iter()
        .min_by(|left, right| distance(left).total_cmp(&distance(right)))
}

fn coolest_planet(planets: &[EarthLikePlanet]) -> Option<&EarthLikePlanet> {
    planets
        .iter()
        .min_by(|left, right| left.insolation.total_cmp(&right.insolation))
}

fn widest_orbit(planets: &[EarthLikePlanet]) -> Option<&EarthLikePlanet> {
    planets.iter().max_by(|left, right| {
        left.orbital_separation.total_cmp(&right.orbital_separation)
    })
}

/// Stat tiles as (label, value, detail), describing the matched planets only.
fn highlight_tiles(
    planets: &[EarthLikePlanet],
) -> [(&'static str, String, String); 4] {
    let dash = || "—".to_string();
    [
        (
            "Confirmed rocky",
            planets.len().to_string(),
            "measured mass, 4–8 g/cm³".to_string(),
        ),
        closest_to_earth(planets).map_or(
            ("Closest to Earth", dash(), String::new()),
            |planet| {
                (
                    "Closest to Earth",
                    planet.name.clone(),
                    format!(
                        "{:.2} R⊕ · {:.2} M⊕",
                        planet.planet_radius, planet.planet_mass
                    ),
                )
            },
        ),
        coolest_planet(planets).map_or(
            ("Coolest", dash(), String::new()),
            |planet| {
                (
                    "Coolest",
                    format!("{:.0}×", planet.insolation),
                    format!("Earth's light · {}", planet.name),
                )
            },
        ),
        widest_orbit(planets).map_or(
            ("Widest orbit", dash(), String::new()),
            |planet| {
                (
                    "Widest orbit",
                    format!("{:.2} AU", planet.orbital_separation),
                    format!("{} · Earth: 1 AU", planet.name),
                )
            },
        ),
    ]
}

fn chart_specs(planets: &[EarthLikePlanet]) -> [ScatterChartSpec; 3] {
    let points = |x: fn(&EarthLikePlanet) -> f64,
                  y: fn(&EarthLikePlanet) -> f64| {
        planets
            .iter()
            .map(|planet| ScatterPoint {
                x: x(planet),
                y: y(planet),
                title: format!(
                    "{}: {:.2} M⊕, {:.2} R⊕, {:.1} g/cm³, {:.0}× Earth's light, {:.3} AU",
                    planet.name,
                    planet.planet_mass,
                    planet.planet_radius,
                    planet.density,
                    planet.insolation,
                    planet.orbital_separation,
                ),
            })
            .collect::<Vec<_>>()
    };
    let closest = closest_to_earth(planets).map(|planet| Callout {
        x: planet.planet_mass,
        y: planet.planet_radius,
        text: format!(
            "{} · closest to Earth, {:.0}× its light",
            planet.name, planet.insolation
        ),
        left: false,
    });
    let coolest = coolest_planet(planets);
    let curve = (0..=40)
        .map(|step| {
            let mass = MASS_AXIS.min
                * (MASS_AXIS.max / MASS_AXIS.min).powf(f64::from(step) / 40.0);
            (mass, mass.powf(EARTH_LIKE_EXPONENT))
        })
        .collect::<Vec<_>>();
    let count = planets.len();

    [
        ScatterChartSpec {
            title: "Planet radius versus mass",
            description: format!(
                "{count} rocky planets by mass and radius on log axes centred on Earth, with an Earth-like composition curve."
            ),
            x: MASS_AXIS,
            y: RADIUS_AXIS,
            points: points(
                |planet| planet.planet_mass,
                |planet| planet.planet_radius,
            ),
            earth: (1.0, 1.0),
            earth_label: "Earth: 1 M⊕, 1 R⊕",
            earth_name: "Earth",
            x_band: None,
            y_band: None,
            curve: Some((curve, "Earth-like composition")),
            callout: closest,
        },
        ScatterChartSpec {
            title: "Planet density versus stellar flux",
            description: format!(
                "{count} rocky planets by stellar flux and density. The Earth-like light zone is empty."
            ),
            x: LIGHT_AXIS,
            y: DENSITY_AXIS,
            points: points(|planet| planet.insolation, |planet| planet.density),
            earth: (1.0, 5.51),
            earth_label: "Earth: 1× flux, 5.51 g/cm³",
            earth_name: "Earth",
            x_band: Some(Band {
                from: 0.25,
                to: 2.0,
                label: "Earth-like light",
                note: Some("none confirmed yet"),
            }),
            y_band: Some(Band {
                from: ROCKY_DENSITY.0,
                to: ROCKY_DENSITY.1,
                label: "Rocky (4–8 g/cm³)",
                note: None,
            }),
            curve: None,
            callout: coolest.map(|planet| Callout {
                x: planet.insolation,
                y: planet.density,
                text: format!(
                    "{} · coolest, {:.0}×",
                    planet.name, planet.insolation
                ),
                left: true,
            }),
        },
        ScatterChartSpec {
            title: "Host star temperature versus orbital distance",
            description: format!(
                "{count} rocky planets by orbital distance and host star temperature; Earth orbits a 5,772 K Sun at 1 AU."
            ),
            x: ORBIT_AXIS,
            y: STAR_AXIS,
            points: points(
                |planet| planet.orbital_separation,
                |planet| planet.temperature,
            ),
            earth: (1.0, 5_772.0),
            earth_label: "Earth: 1 AU around a 5,772 K star",
            earth_name: "Earth",
            x_band: Some(Band {
                from: 0.39,
                to: 1.5,
                label: "Mercury to Mars",
                note: None,
            }),
            y_band: Some(Band {
                from: 5_300.0,
                to: 6_300.0,
                label: "Sun-like (5,300–6,300 K)",
                note: None,
            }),
            curve: None,
            callout: None,
        },
    ]
}

#[derive(Clone)]
pub struct EarthLikePlanetsLazy;

#[lazy_route]
impl LazyRoute for EarthLikePlanetsLazy {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! { <EarthLikePlanetsPage/> }.into_any()
    }
}

#[derive(Clone, Copy)]
struct BaselineCounts {
    all: usize,
    sunlike: usize,
    earth_sized: usize,
    with_mass: usize,
    rocky: usize,
    filled: usize,
}

impl BaselineCounts {
    fn from_data(data: &EarthLikePlanetsData) -> Self {
        Self {
            all: data.all,
            sunlike: data.sunlike,
            earth_sized: data.earth_sized,
            with_mass: data.with_mass,
            rocky: data.planets.len(),
            filled: data.planets.iter().filter(|planet| planet.filled).count(),
        }
    }

    fn rows(self) -> [(&'static str, usize); 5] {
        [
            ("All archive planets", self.all),
            ("Sun-like host (5,300–6,300 K)", self.sunlike),
            ("Earth-sized (≤ 1.6 R⊕)", self.earth_sized),
            ("Measured mass", self.with_mass),
            ("Rocky density (4–8 g/cm³)", self.rocky),
        ]
    }
}

#[component]
pub fn EarthLikePlanetsPage() -> impl IntoView {
    let data =
        Resource::new(|| (), |_| async move { get_earth_like_planets().await });

    view! {
        <Title text=title_with_site(PAGE_TITLE)/>
        <Meta name="description" content=PAGE_DESCRIPTION/>
        <SocialMeta
            title=title_with_site(PAGE_TITLE)
            description=PAGE_DESCRIPTION
            path=EARTH_LIKE_PLANETS_PATH
        />
        <Link rel="canonical" href=canonical_url(EARTH_LIKE_PLANETS_PATH)/>
        <StructuredData value=insight_dataset_schema(
            PAGE_TITLE,
            PAGE_DESCRIPTION,
            EARTH_LIKE_PLANETS_PATH,
            "https://exoplanetarchive.ipac.caltech.edu/docs/API_PS_columns.html",
        )/>

        <div class="insights-page">
            <div class="insights-page__container">
                <A href="/insights" attr:class="insights-page__back-link">
                    <span>"←"</span>
                    <span>"Back to Insights"</span>
                </A>

                <section class="insight-detail-shell">
                    <div class="insight-detail-shell__header">
                        <h1 class="insight-detail-shell__title text-[var(--color-text)]">
                            {PAGE_TITLE}
                        </h1>
                    </div>

                    <Suspense fallback=EarthLikeLoadingPanel>
                        {move || {
                            data.get().map(|result| match result {
                                Ok(data) => {
                                    view! { <EarthLikePlanetsDataView data/> }.into_any()
                                }
                                Err(_) => {
                                    view! { <EarthLikeErrorPanel/> }.into_any()
                                }
                            })
                        }}
                    </Suspense>
                </section>
            </div>
        </div>
    }
}

#[component]
fn EarthLikePlanetsDataView(data: EarthLikePlanetsData) -> impl IntoView {
    let baseline = BaselineCounts::from_data(&data);
    let tiles = highlight_tiles(&data.planets);
    let coolest =
        coolest_planet(&data.planets).map_or(0.0, |planet| planet.insolation);
    let widest = widest_orbit(&data.planets)
        .map_or(0.0, |planet| planet.orbital_separation);
    let [mass_radius, density_light, orbit_star] = chart_specs(&data.planets);
    let rows = Signal::stored(data.planets);

    view! {
        <section class="earth-like-panel earth-like-panel--chart" aria-labelledby="earth-like-matching-title">
            <div class="earth-like-panel__header">
                <div>
                    <h2 class="earth-like-panel__title" id="earth-like-matching-title">
                        "Rocky worlds, all too hot"
                    </h2>
                </div>
                <p class="earth-like-panel__snapshot">
                    {match data.data_updated {
                        Some(date) => format!("Catalog data updated {date}"),
                        None => "Catalog update date unavailable".to_string(),
                    }}
                </p>
            </div>

            <dl class="earth-like-stats">
                {tiles
                    .into_iter()
                    .map(|(label, value, detail)| {
                        view! {
                            <div class="earth-like-stat">
                                <dt>{label}</dt>
                                <dd>{value}</dd>
                                <p class="earth-like-stat__detail">{detail}</p>
                            </div>
                        }
                    })
                    .collect_view()}
            </dl>

            <div class="scatter-chart__heading">
                <h3 class="scatter-chart__title">"Mass and radius"</h3>
            </div>
            <ScatterChart spec=mass_radius/>
            <p class="scatter-chart__note">
                "Earth sits at the centre. Planets near the curve have an Earth-like mix of rock and iron: in size and mass these are close cousins."
            </p>

            <div class="scatter-chart__heading">
                <h3 class="scatter-chart__title">"Density and starlight"</h3>
            </div>
            <ScatterChart spec=density_light/>
            <p class="scatter-chart__note">
                {format!(
                    "Every one receives at least {coolest:.0}× Earth's light. No Earth-sized planet with Earth-like light around a Sun-like star has a measured mass yet: masses are far easier to measure for planets close to their star."
                )}
            </p>

            <div class="scatter-chart__heading">
                <h3 class="scatter-chart__title">"Orbit and host star"</h3>
            </div>
            <ScatterChart spec=orbit_star/>
            <p class="scatter-chart__note">
                {format!(
                    "The hosts are Sun-like, but the orbits are not: the widest is {widest:.2} AU, well inside Mercury's orbit (0.39 AU)."
                )}
            </p>
        </section>

        <SearchCriteriaPanel baseline/>

        <section class="earth-like-panel earth-like-panel--rows" aria-labelledby="earth-like-rows-title">
            <div class="earth-like-panel__header">
                <div>
                    <p class="earth-like-panel__eyebrow">"Catalog rows"</p>
                    <h2 class="earth-like-panel__title" id="earth-like-rows-title">
                        "Planet rows"
                    </h2>
                </div>
            </div>

            <div class="earth-like-results">
                <EarthLikeResultsTable rows/>
            </div>
        </section>
    }
}

#[component]
fn SearchCriteriaPanel(baseline: BaselineCounts) -> impl IntoView {
    let active_tab = RwSignal::new(0);
    let rows = baseline.rows();
    let max_count = rows
        .iter()
        .map(|(_, count)| *count)
        .max()
        .unwrap_or(1)
        .max(1);

    view! {
        <section class="earth-like-panel earth-like-panel--criteria" aria-labelledby="earth-like-criteria-title">
            <div class="earth-like-panel__header">
                <div>
                    <h2 class="earth-like-panel__title" id="earth-like-criteria-title">
                        "How planets are selected"
                    </h2>
                </div>
            </div>

            <div class="earth-like-criteria">
                <article class="earth-like-criterion">
                    <h3 class="earth-like-criterion__title">"Sun-like host"</h3>
                    <p class="earth-like-criterion__text">
                        "Effective temperature 5,300–6,300 K, with known stellar radius and orbit."
                    </p>
                </article>
                <article class="earth-like-criterion">
                    <h3 class="earth-like-criterion__title">"Earth-sized"</h3>
                    <p class="earth-like-criterion__text">"Planet radius ≤ 1.6 R⊕."</p>
                </article>
                <article class="earth-like-criterion">
                    <h3 class="earth-like-criterion__title">"Measured mass"</h3>
                    <p class="earth-like-criterion__text">
                        "A true mass, not a minimum mass (M sin i) or an upper limit."
                    </p>
                </article>
                <article class="earth-like-criterion">
                    <h3 class="earth-like-criterion__title">"Rocky density"</h3>
                    <p class="earth-like-criterion__text">
                        {format!(
                            "{}–{} g/cm³, derived as 5.51 × M / R³ in Earth units.",
                            ROCKY_DENSITY.0,
                            ROCKY_DENSITY.1,
                        )}
                    </p>
                </article>
            </div>

            <details class="earth-like-disclosure">
                <summary>"Methodology and reproducible SQL"</summary>
                <div class="earth-like-disclosure__body">
                    <p class="earth-like-disclosure__text">
                        {format!(
                            "Builds one row per planet from the exoplanets table. Each field takes the archive-default value (default_flag = 1); when that is missing it takes the mean of the planet's other solutions, and a missing orbit is derived from the orbital period and stellar mass (Kepler's third law). {} of {} planets needed at least one filled value. Stellar flux is (R★/R☉)² × (T★/5772 K)⁴ / (a/AU)². Densities above 8 g/cm³ usually come from unreliable masses and are excluded.",
                            baseline.filled,
                            baseline.rocky,
                        )}
                    </p>

                    <Tabs id="earth-like-method" label="Research details" labels=&["Selection steps", "SQL"] active=active_tab/>
                    <TabPanel id="earth-like-method" index=0 active=active_tab>
                        <ol class="earth-like-steps">
                            {rows
                                .into_iter()
                                .map(|(label, count)| {
                                    let width = 100.0 * count as f64 / max_count as f64;
                                    view! {
                                        <li class="earth-like-step">
                                            <div class="earth-like-step__header">
                                                <span>{label}</span>
                                                <span class="earth-like-step__count">{count}</span>
                                            </div>
                                            <div class="earth-like-step__track" aria-hidden="true">
                                                <span
                                                    class="earth-like-step__bar"
                                                    style=format!("width: {width:.1}%")
                                                ></span>
                                            </div>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ol>
                    </TabPanel>

                    <TabPanel id="earth-like-method" index=1 active=active_tab>
                        <pre class="earth-like-sql"><code>{PLANETS_QUERY}</code></pre>
                    </TabPanel>
                </div>
            </details>
        </section>
    }
}

#[component]
fn EarthLikeLoadingPanel() -> impl IntoView {
    view! {
        <div class="earth-like-panel earth-like-panel--loading">
            <p class="earth-like-panel__loading-label">"Loading insight data"</p>
        </div>
    }
}

#[component]
fn EarthLikeErrorPanel() -> impl IntoView {
    view! {
        <div class="earth-like-panel earth-like-panel--error">
            <p class="earth-like-panel__error-title">"Error loading insight"</p>
            <p class="earth-like-panel__error-message">"The catalog results are temporarily unavailable."</p>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::{EarthLikePlanet, closest_to_earth, highlight_tiles};

    fn planet(
        name: &str,
        mass: f64,
        radius: f64,
        light: f64,
        orbit: f64,
    ) -> EarthLikePlanet {
        EarthLikePlanet {
            name: name.to_string(),
            hostname: "Host".to_string(),
            temperature: 5800.0,
            stellar_radius: 1.0,
            orbital_separation: orbit,
            insolation: light,
            planet_radius: radius,
            planet_mass: mass,
            density: 5.5,
            filled: false,
        }
    }

    #[test]
    fn closest_to_earth_uses_mass_and_radius_together() {
        let planets = [
            planet("Same size, heavy", 4.0, 1.0, 100.0, 0.1),
            planet("Near twin", 1.2, 1.05, 900.0, 0.02),
        ];
        assert_eq!(closest_to_earth(&planets).unwrap().name, "Near twin");
    }

    #[test]
    fn tiles_describe_matched_planets() {
        let planets = [
            planet("Hot b", 1.2, 1.05, 900.0, 0.02),
            planet("Warm c", 4.0, 1.5, 123.4, 0.15),
        ];
        let tiles = highlight_tiles(&planets);
        assert_eq!(tiles[0].1, "2");
        assert_eq!(tiles[1].1, "Hot b");
        assert_eq!(tiles[2].1, "123×");
        assert_eq!(tiles[3].1, "0.15 AU");
    }

    #[test]
    fn tiles_handle_no_matches() {
        let tiles = highlight_tiles(&[]);
        assert_eq!(tiles[0].1, "0");
        assert!(tiles[1..].iter().all(|tile| tile.1 == "—"));
    }
}
