use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};
use leptos_router::LazyRoute;
use leptos_router::components::A;
use leptos_router::lazy_route;

use super::exomoon_papers::{ExomoonResearch, PaperLink};
use super::exomoon_results::ExomoonResultsTable;
use crate::components::charts::scatter::{
    Axis, ScatterChart, ScatterChartSpec, ScatterPoint,
};
use crate::metadata_helpers::{canonical_url, title_with_site};
use crate::server::functions::exomoon_hosts::{
    Estimate, ExomoonHost, ExomoonHostsData, HOSTS_QUERY, get_exomoon_hosts,
};
use crate::structured_data::{StructuredData, insight_dataset_schema};

pub const EXOMOON_HOSTS_PATH: &str = "/insights/gas-giant-moons";
const PAGE_TITLE: &str = "Could a gas giant have a habitable moon?";
const PAGE_DESCRIPTION: &str = "Which known giant planets could have a habitable moon, and how many such moons might exist: a pessimistic and an optimistic estimate.";

const ORBIT_AXIS: Axis = Axis {
    label: "Orbital distance (AU)",
    min: 0.5,
    max: 10.0,
    log: true,
    ticks: &[0.6, 1.0, 2.0, 5.0, 10.0],
    tick_suffix: "",
};
const HILL_AXIS: Axis = Axis {
    label: "Hill radius (million km)",
    min: 1.0,
    max: 200.0,
    log: true,
    ticks: &[1.0, 5.0, 10.0, 50.0, 100.0, 200.0],
    tick_suffix: "",
};

/// How many planets are left after each question, under one estimate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Funnel {
    light: usize,
    time: usize,
    mass: usize,
}

impl Funnel {
    fn new(planets: &[ExomoonHost], estimate: Estimate) -> Self {
        let lit = planets.iter().filter(|planet| planet.right_light(estimate));
        let old = lit.clone().filter(|planet| planet.enough_time(estimate));
        Self {
            light: lit.count(),
            time: old.count(),
            mass: planets
                .iter()
                .filter(|planet| planet.passes_all(estimate))
                .count(),
        }
    }
}

/// Assumptions for the Galaxy-wide estimate. Shares are fractions.
struct GalaxyAssumptions {
    /// Billions.
    stars: f64,
    /// Share of G and K stars with a giant in the habitable zone: the ends of
    /// the error bars in Hill et al. 2018.
    g_with_giant: f64,
    k_with_giant: f64,
    /// Share of those giants with a large enough moon. A guess.
    with_moon: f64,
}

const G_STAR_SHARE: f64 = 0.07;
const K_STAR_SHARE: f64 = 0.11;
const GALAXY_PESSIMISTIC: GalaxyAssumptions = GalaxyAssumptions {
    stars: 100.0,
    g_with_giant: 0.046,
    k_with_giant: 0.084,
    with_moon: 0.001,
};
const GALAXY_OPTIMISTIC: GalaxyAssumptions = GalaxyAssumptions {
    stars: 400.0,
    g_with_giant: 0.084,
    k_with_giant: 0.146,
    with_moon: 0.1,
};

impl GalaxyAssumptions {
    /// Giants in the habitable zone, in billions.
    fn giants(&self) -> f64 {
        self.stars
            * (G_STAR_SHARE * self.g_with_giant
                + K_STAR_SHARE * self.k_with_giant)
    }

    /// Moons in millions, rounded to one significant digit.
    fn moons(&self) -> f64 {
        let millions = self.giants() * self.with_moon * 1000.0;
        let scale = 10f64.powf(millions.log10().floor());
        (millions / scale).round() * scale
    }
}

fn hill_chart_spec(planets: &[ExomoonHost]) -> ScatterChartSpec {
    ScatterChartSpec {
        title: "Hill radius versus orbital distance",
        description: format!(
            "{} giant planets in the wide habitable zone by orbital distance and Hill radius, with Jupiter as the reference.",
            planets.len()
        ),
        x: ORBIT_AXIS,
        y: HILL_AXIS,
        points: planets
            .iter()
            .map(|planet| ScatterPoint {
                x: planet.orbital_separation,
                y: planet.hill_radius_km / 1_000_000.0,
                title: format!(
                    "{}: {:.2} AU, Hill radius {:.1} million km",
                    planet.name,
                    planet.orbital_separation,
                    planet.hill_radius_km / 1_000_000.0,
                ),
            })
            .collect(),
        earth: (5.2, 50.5),
        earth_label: "Jupiter: 5.2 AU, 50.5 million km at its closest to the Sun",
        earth_name: "Jupiter",
        x_band: None,
        y_band: None,
        curve: None,
        callout: None,
    }
}

#[derive(Clone)]
pub struct ExomoonHostsLazy;

#[lazy_route]
impl LazyRoute for ExomoonHostsLazy {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! { <ExomoonHostsPage/> }.into_any()
    }
}

#[component]
pub fn ExomoonHostsPage() -> impl IntoView {
    let data = Resource::new(|| (), |_| async move { get_exomoon_hosts().await });

    view! {
        <Title text=title_with_site(PAGE_TITLE)/>
        <Meta name="description" content=PAGE_DESCRIPTION/>
        <crate::components::social_meta::SocialMeta
            title=title_with_site(PAGE_TITLE)
            description=PAGE_DESCRIPTION
            path=EXOMOON_HOSTS_PATH
        />
        <Link rel="canonical" href=canonical_url(EXOMOON_HOSTS_PATH)/>
        <StructuredData value=insight_dataset_schema(
            PAGE_TITLE,
            PAGE_DESCRIPTION,
            EXOMOON_HOSTS_PATH,
            "https://exoplanetarchive.ipac.caltech.edu/docs/API_PS_columns.html",
        )/>

        <div class="insights-page exomoon-page">
            <div class="insights-page__container">
                <A href="/insights" attr:class="insights-page__back-link">
                    <span>"←"</span>
                    <span>"Back to Insights"</span>
                </A>

                <section class="insight-detail-shell">
                    <header class="exomoon-intro">
                        <h1 class="insight-detail-shell__title text-[var(--color-text)]">
                            {PAGE_TITLE}
                        </h1>
                        <p class="exomoon-text">
                            "A gas giant has no surface to live on. But many giants orbit at a comfortable distance from their star, and a large rocky moon there could have air and oceans. No moon outside the Solar System has been confirmed yet, so this page is informed speculation: we ask one question at a time and count which known planets are left."
                        </p>
                    </header>

                    <Suspense fallback=ExomoonLoadingPanel>
                        {move || {
                            data.get().map(|result| match result {
                                Ok(data) => {
                                    view! { <ExomoonHostsDataView data/> }.into_any()
                                }
                                Err(_) => {
                                    view! { <ExomoonErrorPanel/> }.into_any()
                                }
                            })
                        }}
                    </Suspense>

                    <ExomoonResearch/>
                </section>
            </div>
        </div>
    }
}

/// One question: a heading, its explanation and, usually, an estimate.
#[component]
fn Question(
    id: &'static str,
    title: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="earth-like-panel exomoon-panel" aria-labelledby=id>
            <h2 class="earth-like-panel__title" id=id>{title}</h2>
            {children()}
        </section>
    }
}

/// The pessimistic and optimistic answer, side by side.
#[component]
fn EstimatePair(
    pessimistic: String,
    pessimistic_note: &'static str,
    optimistic: String,
    optimistic_note: &'static str,
) -> impl IntoView {
    view! {
        <dl class="exomoon-estimates">
            <div class="earth-like-stat">
                <dt>"Pessimistic"</dt>
                <dd>{pessimistic}</dd>
                <p class="earth-like-stat__detail">{pessimistic_note}</p>
            </div>
            <div class="earth-like-stat">
                <dt>"Optimistic"</dt>
                <dd>{optimistic}</dd>
                <p class="earth-like-stat__detail">{optimistic_note}</p>
            </div>
        </dl>
    }
}

/// Earth's Hill sphere to scale: 1.5 million km is 130 units.
#[component]
fn HillDiagram() -> impl IntoView {
    view! {
        <figure class="exomoon-hill">
            <svg viewBox="0 0 560 290" role="img" aria-labelledby="exomoon-hill-caption">
                <circle class="exomoon-hill__sphere" cx="150" cy="145" r="130"/>
                <circle class="exomoon-hill__stable" cx="150" cy="145" r="52"/>
                <circle class="exomoon-hill__orbit" cx="150" cy="145" r="33.3"/>
                <circle class="exomoon-hill__earth" cx="150" cy="145" r="5"/>
                <circle class="exomoon-hill__moon" cx="150" cy="111.7" r="3.5"/>

                <line class="exomoon-hill__leader" x1="215" y1="32" x2="310" y2="32"/>
                <text class="exomoon-hill__label" x="318" y="37">"Hill radius: 1.5 million km"</text>
                <line class="exomoon-hill__leader" x1="154" y1="111.7" x2="310" y2="111.7"/>
                <text class="exomoon-hill__label" x="318" y="116">"The Moon: 0.38 million km"</text>
                <line class="exomoon-hill__leader" x1="198" y1="165" x2="310" y2="165"/>
                <text class="exomoon-hill__label" x="318" y="170">"Stable zone: 0.6 million km"</text>
            </svg>
            <figcaption class="exomoon-note" id="exomoon-hill-caption">
                "Earth's Hill radius, stable zone and Moon. Distances are to scale; Earth and the Moon are drawn larger."
            </figcaption>
        </figure>
    }
}

#[component]
fn ExomoonHostsDataView(data: ExomoonHostsData) -> impl IntoView {
    let giants = data.giants;
    let pessimistic = Funnel::new(&data.planets, Estimate::Pessimistic);
    let optimistic = Funnel::new(&data.planets, Estimate::Optimistic);
    let tightest_zone = data
        .planets
        .iter()
        .map(|planet| planet.stable_zone_km / 1_000_000.0)
        .reduce(f64::min);
    let hill_spec = hill_chart_spec(&data.planets);
    let rows = Signal::stored(data.planets);

    view! {
        <div class="exomoon-sections">
            <Question id="exomoon-answer" title="The short answer">
                <p class="exomoon-text">
                    {format!("Possibly. We know {giants} giant planets with a measured mass. This many pass every test below:")}
                </p>
                <EstimatePair
                    pessimistic=pessimistic.mass.to_string()
                    pessimistic_note="strict limits, age must be known"
                    optimistic=optimistic.mass.to_string()
                    optimistic_note="generous limits, unknown age allowed"
                />
                <p class="exomoon-note">
                    "Passing means a habitable moon is possible, not that there is one. "
                    {match data.data_updated {
                        Some(date) => format!("Catalog data updated {date}."),
                        None => String::new(),
                    }}
                </p>
            </Question>

            <Question id="exomoon-why" title="Why look around gas giants?">
                <p class="exomoon-text">
                    "Because that is where the moons are in our own Solar System. "
                    <PaperLink href="https://science.nasa.gov/jupiter/jupiter-moons/">"Jupiter has 115 known moons"</PaperLink>
                    " and "
                    <PaperLink href="https://science.nasa.gov/saturn/moons/">"Saturn has 293"</PaperLink>
                    ". The four rocky planets have three between them: our Moon and the two tiny moons of Mars."
                </p>
                <p class="exomoon-text">
                    "Some of these moons are worlds in their own right. Jupiter's Ganymede and Saturn's Titan are wider than Mercury, and Titan has a thick atmosphere. But they are far from the Sun and frozen. A giant planet closer to its star could have warmer moons."
                </p>
            </Question>

            <Question id="exomoon-light" title="1. Is there the right amount of light?">
                <p class="exomoon-text">
                    "A moon travels with its planet, so it gets about the same starlight. The planet must therefore orbit in the star's habitable zone, where water could stay liquid. We use the limits from "
                    <PaperLink href="https://arxiv.org/abs/1404.5292">"Kopparapu et al. (2014)"</PaperLink>
                    ". The strict zone is based on climate models, with the inner edge for a small world of 0.1 Earth masses. The wide zone runs from the light Venus had when it may last have had water to the light early Mars had."
                </p>
                <EstimatePair
                    pessimistic=format!("{} planets", pessimistic.light)
                    pessimistic_note="in the strict habitable zone"
                    optimistic=format!("{} planets", optimistic.light)
                    optimistic_note="in the wide habitable zone"
                />
            </Question>

            <Question id="exomoon-room" title="2. Can the planet hold on to a moon?">
                <p class="exomoon-text">
                    "Both the planet and the star pull on a moon. Close to the planet, the planet wins. The distance where its hold ends is called the "
                    <strong>"Hill radius"</strong>
                    ". It is larger for heavier planets and for planets farther from their star."
                </p>
                <HillDiagram/>
                <p class="exomoon-text">
                    "Near the edge, orbits do not last. Simulations show that a moon stays put only within about 40% of the Hill radius ("
                    <PaperLink href="https://arxiv.org/abs/2005.06521">"Rosario-Franco et al. 2020"</PaperLink>
                    "). Too close is bad as well: tides can heat a moon until its oceans boil away ("
                    <PaperLink href="https://arxiv.org/abs/1209.5323">"Heller & Barnes 2013"</PaperLink>
                    ")."
                </p>
                {tightest_zone.map(|zone| view! {
                    <p class="exomoon-text">
                        {format!("Room is not the problem. Even the tightest stable zone among these planets reaches {zone:.1} million km, about {:.0} times the distance from Earth to the Moon. This question removes no planets.", zone / 0.384)}
                    </p>
                })}
            </Question>

            <Question id="exomoon-time" title="3. Has there been enough time?">
                <p class="exomoon-text">
                    "Life needs time. The oldest widely accepted signs of life on Earth are about 3.5 billion years old, from when Earth was about 1 billion years old. We ask for twice that: a system at least 2 billion years old. This cutoff is our choice, and star ages are often uncertain."
                </p>
                <p class="exomoon-text">
                    "The moon must also survive that long. Tides slowly shift its orbit until it is lost, and this happens faster when the planet is close to its star. Around small, dim stars the habitable zone is close in, so this matters. But around stars heavier than half the Sun, a Jupiter-like planet in Earth-like light can keep even an Earth-mass moon for 5 billion years ("
                    <PaperLink href="https://arxiv.org/abs/astro-ph/0205035">"Barnes & O'Brien 2002"</PaperLink>
                    "). Every star counted here has at least 0.6 times the Sun's mass."
                </p>
                <EstimatePair
                    pessimistic=format!("{} planets", pessimistic.time)
                    pessimistic_note="known to be at least 2 billion years old"
                    optimistic=format!("{} planets", optimistic.time)
                    optimistic_note="at least 2 billion years old, or age unknown"
                />
            </Question>

            <Question id="exomoon-mass" title="4. Can a big enough moon form?">
                <p class="exomoon-text">
                    "This is the hardest test. A moon needs about 0.1 Earth masses, roughly the mass of Mars, to keep its air for billions of years ("
                    <PaperLink href="https://doi.org/10.1038/385234a0">"Williams et al. 1997"</PaperLink>
                    "). But all the moons of a giant planet together tend to weigh only about 1/10,000 of the planet ("
                    <PaperLink href="https://doi.org/10.1038/nature04860">"Canup & Ward 2006"</PaperLink>
                    "). Jupiter is too light: its four big moons together have only about 0.07 Earth masses."
                </p>
                <p class="exomoon-text">
                    "So the planet should be about 1,000 Earth masses, or 3 Jupiters. Models do form Mars-mass moons around such planets ("
                    <PaperLink href="https://arxiv.org/abs/1410.5802">"Heller & Pudritz 2015"</PaperLink>
                    "). The optimistic count allows moons twice as heavy as the rule, as Jupiter's are, so 500 Earth masses is enough. Both counts assume that most of the mass ends up in one moon. A planet could also capture a large moon, which neither count includes."
                </p>
                <EstimatePair
                    pessimistic=format!("{} planets", pessimistic.mass)
                    pessimistic_note="at least 1,000 Earth masses"
                    optimistic=format!("{} planets", optimistic.mass)
                    optimistic_note="at least 500 Earth masses"
                />
            </Question>

            <Question id="exomoon-planets" title="Which planets are left?">
                <p class="exomoon-text">
                    "These planets pass all four questions. Switch between the two estimates, or show every giant in the wide habitable zone."
                </p>
                <div class="earth-like-results exomoon-results">
                    <ExomoonResultsTable rows/>
                </div>
            </Question>

            <Question id="exomoon-tides" title="Could a moon be habitable outside the zone?">
                <p class="exomoon-text">
                    "Perhaps. So far we have counted only starlight, but a moon can have a second source of heat. If its orbit is slightly stretched, the planet's gravity squeezes it again and again, and friction warms its inside. This is called "
                    <strong>"tidal heating"</strong>
                    ". It makes Jupiter's moon "
                    <PaperLink href="https://science.nasa.gov/jupiter/jupiter-moons/io/">"Io"</PaperLink>
                    " the most volcanic world in the Solar System, and it probably helps keep an ocean liquid under the ice of Europa."
                </p>
                <p class="exomoon-text">
                    "This could extend the habitable zone outward. A moon of more than 0.1 Earth masses, about as far from its planet as Jupiter's big moons, could have a mild surface during periods when its tidal heating is 1 to 100 times that of Io ("
                    <PaperLink href="https://arxiv.org/abs/astro-ph/0604413">"Scharf 2006"</PaperLink>
                    "). Inside the zone, the same heat can be too much and boil the oceans away."
                </p>
                <p class="exomoon-text">
                    "Tidal heating depends on the moon's own orbit, which we cannot see. So neither estimate includes it, and giants beyond the habitable zone could add to both."
                </p>
            </Question>

            <GalaxyEstimate/>

            <Question id="exomoon-found" title="Has anyone found one?">
                <p class="exomoon-text">
                    "Not for certain. There are two well-known candidates, around Kepler-1625 b and "
                    <PaperLink href="https://arxiv.org/abs/2201.04643">"Kepler-1708 b"</PaperLink>
                    ". One team argued in 2024 that "
                    <PaperLink href="https://doi.org/10.1038/s41550-023-02148-w">"large moons are unlikely around both"</PaperLink>
                    "; the discoverers replied that "
                    <PaperLink href="https://arxiv.org/abs/2401.10333">"both remain viable"</PaperLink>
                    ". Neither planet has a measured mass in the catalog, so neither is in our counts."
                </p>
            </Question>

            <section class="earth-like-panel exomoon-panel" aria-labelledby="exomoon-method-title">
                <h2 class="earth-like-panel__title" id="exomoon-method-title">"How we counted"</h2>
                <ul class="exomoon-method">
                    <li>"Giant planet: radius of at least 6 Earth radii, or mass of at least 30 Earth masses if the radius is unknown. Mass no more than 13 Jupiters."</li>
                    <li>"Star: at least 0.6 Sun masses and under 1.5 Sun radii, which leaves out red dwarfs and evolved stars."</li>
                    <li>"Orbit: at least 0.6 AU, eccentricity no more than 0.5. Unknown eccentricity counts as zero."</li>
                    <li>"Light: averaged over the orbit. On a stretched orbit, a moon can still leave the zone for part of the year."</li>
                    <li>"Mass marked ≥ is a minimum, so the true mass, moon mass and stable zone can be larger. More planets may qualify."</li>
                    <li>"Hill radius: measured at the planet's closest point to the star. It is approximate for planets with two suns."</li>
                </ul>

                <details class="earth-like-disclosure">
                    <summary>"Hill radius chart and SQL"</summary>
                    <div class="earth-like-disclosure__body">
                        <ScatterChart spec=hill_spec/>
                        <p class="earth-like-disclosure__text">
                            "Each value is the archive's default, or the mean of the planet's other solutions if the default is missing. Missing ages come from the host-star table; ages given only as limits are ignored. The query returns giants on suitable orbits; the light, age and mass limits are applied afterwards."
                        </p>
                        <pre class="earth-like-sql"><code>{HOSTS_QUERY}</code></pre>
                    </div>
                </details>
            </section>
        </div>
    }
}

#[component]
fn GalaxyEstimate() -> impl IntoView {
    let row = |label: &'static str, value: fn(&GalaxyAssumptions) -> String| {
        view! {
            <tr>
                <th scope="row">{label}</th>
                <td>{value(&GALAXY_PESSIMISTIC)}</td>
                <td>{value(&GALAXY_OPTIMISTIC)}</td>
            </tr>
        }
    };

    view! {
        <Question id="exomoon-galaxy" title="How many could there be in the Galaxy?">
            <p class="exomoon-text">
                "Here we leave the catalog and speculate. We take the number of stars, the share with a giant planet in the habitable zone, and guess how many of those giants have a big enough moon."
            </p>
            <EstimatePair
                pessimistic=format!("~{:.0} million", GALAXY_PESSIMISTIC.moons())
                pessimistic_note="moons, if 1 giant in 1,000 has one"
                optimistic=format!("~{:.0} million", GALAXY_OPTIMISTIC.moons())
                optimistic_note="moons, if 1 giant in 10 has one"
            />
            <div class="exomoon-assumptions">
                <table>
                    <thead>
                        <tr>
                            <th scope="col">"Assumption"</th>
                            <th scope="col">"Pessimistic"</th>
                            <th scope="col">"Optimistic"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {row("Stars in the Galaxy", |a| format!("{:.0} billion", a.stars))}
                        {row("Sun-like (G) stars", |_| format!("{:.0}%", G_STAR_SHARE * 100.0))}
                        {row("Orange (K) stars", |_| format!("{:.0}%", K_STAR_SHARE * 100.0))}
                        {row("G stars with a giant in the zone", |a| format!("{:.1}%", a.g_with_giant * 100.0))}
                        {row("K stars with a giant in the zone", |a| format!("{:.1}%", a.k_with_giant * 100.0))}
                        {row("Giants in the zone", |a| format!("{:.1} billion", a.giants()))}
                        {row("Giants with a big enough moon (our guess)", |a| format!("1 in {:.0}", 1.0 / a.with_moon))}
                    </tbody>
                </table>
            </div>
            <p class="exomoon-note">
                "The last row is a pure guess, and it matters most. The giant-planet shares are the ends of the error bars in "
                <PaperLink href="https://arxiv.org/abs/1805.03370">"Hill et al. (2018)"</PaperLink>
                ", who count every planet above 3 Earth radii, including ones much smaller than the giants on this page. Star counts: "
                <PaperLink href="https://www.theregister.com/offbeat/2020/06/17/looking-for-a-home-off-world-take-your-pick-astroboffins-estimate-there-are-nearly-6bn-earth-likes-in-the-milky-way/379404">"G stars"</PaperLink>
                ", "
                <PaperLink href="https://www.universetoday.com/articles/stellar-habitability-in-our-neighbourhood">"K stars near the Sun and the Galaxy total"</PaperLink>
                ". We leave out red dwarfs, whose habitable zones are so close in that moons are easily lost or overheated ("
                <PaperLink href="https://arxiv.org/abs/1707.07040">"Zollinger et al. 2017"</PaperLink>
                ")."
            </p>
        </Question>
    }
}

#[component]
fn ExomoonLoadingPanel() -> impl IntoView {
    view! {
        <div class="earth-like-panel exomoon-panel earth-like-panel--loading">
            <p class="earth-like-panel__loading-label">"Loading insight data"</p>
        </div>
    }
}

#[component]
fn ExomoonErrorPanel() -> impl IntoView {
    view! {
        <div class="earth-like-panel exomoon-panel earth-like-panel--error">
            <p class="earth-like-panel__error-title">"Error loading insight"</p>
            <p class="earth-like-panel__error-message">"The catalog results are temporarily unavailable."</p>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::{Estimate, Funnel, GALAXY_OPTIMISTIC, GALAXY_PESSIMISTIC};
    use crate::server::functions::exomoon_hosts::ExomoonHost;

    fn host(
        conservative_zone: bool,
        age: Option<f64>,
        planet_mass: f64,
    ) -> ExomoonHost {
        ExomoonHost {
            name: "Test b".to_string(),
            hostname: "Test".to_string(),
            orbital_separation: 1.0,
            insolation: 0.8,
            conservative_zone,
            planet_mass,
            mass_is_minimum: false,
            age,
            circumbinary: false,
            distance: None,
            hill_radius_km: 10_000_000.0,
            stable_zone_km: 4_000_000.0,
        }
    }

    #[test]
    fn funnel_applies_each_question_in_turn() {
        let planets = [
            host(true, Some(5.0), 1500.0),
            host(true, Some(5.0), 600.0),
            host(true, None, 1500.0),
            host(true, Some(1.0), 1500.0),
            host(false, Some(5.0), 1500.0),
        ];
        assert_eq!(
            Funnel::new(&planets, Estimate::Pessimistic),
            Funnel {
                light: 4,
                time: 2,
                mass: 1
            }
        );
        assert_eq!(
            Funnel::new(&planets, Estimate::Optimistic),
            Funnel {
                light: 5,
                time: 4,
                mass: 4
            }
        );
    }

    #[test]
    fn galaxy_estimates_follow_their_assumptions() {
        // 100 bn × (7% × 4.6% + 11% × 8.4%) = 1.246 bn giants.
        assert!((GALAXY_PESSIMISTIC.giants() - 1.246).abs() < 1e-9);
        assert_eq!(GALAXY_PESSIMISTIC.moons().round(), 1.0);
        assert!((GALAXY_OPTIMISTIC.giants() - 8.776).abs() < 1e-9);
        assert_eq!(GALAXY_OPTIMISTIC.moons().round(), 900.0);
    }
}
