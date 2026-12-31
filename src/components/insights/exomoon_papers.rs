use leptos::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paper {
    pub title: &'static str,
    pub authors: &'static str,
    pub year: u16,
    pub venue: &'static str,
    pub url: &'static str,
    pub summary: &'static str,
}

pub const PAPERS: &[Paper] = &[
    Paper {
        title: "Habitable moons around extrasolar giant planets",
        authors: "Williams, Kasting & Wade",
        year: 1997,
        venue: "Nature 385, 234",
        url: "https://doi.org/10.1038/385234a0",
        summary: "Habitable moons need at least about 0.1 Earth masses to hold onto an atmosphere.",
    },
    Paper {
        title: "Stability of Satellites Around Close-in Extrasolar Giant Planets",
        authors: "Barnes & O'Brien",
        year: 2002,
        venue: "ApJ 575, 1087",
        url: "https://arxiv.org/abs/astro-ph/0205035",
        summary: "Around stars above 0.5 solar masses, Jupiter-like planets in Earth-like light can keep an Earth-mass moon for 5 billion years.",
    },
    Paper {
        title: "The potential for tidally heated icy and temperate moons around exoplanets",
        authors: "Scharf",
        year: 2006,
        venue: "ApJ 648, 1196",
        url: "https://arxiv.org/abs/astro-ph/0604413",
        summary: "Tidal heating could keep large moons temperate where starlight alone is too weak.",
    },
    Paper {
        title: "A common mass scaling for satellite systems of gaseous planets",
        authors: "Canup & Ward",
        year: 2006,
        venue: "Nature 441, 834",
        url: "https://doi.org/10.1038/nature04860",
        summary: "The moons of a gas giant together have about 1/10,000 of the planet's mass.",
    },
    Paper {
        title: "Stable satellites around extrasolar giant planets",
        authors: "Domingos, Winter & Yokoyama",
        year: 2006,
        venue: "MNRAS 373, 1227",
        url: "https://doi.org/10.1111/j.1365-2966.2006.11104.x",
        summary: "Prograde moons stay stable out to about 0.49 of the planet's Hill radius; retrograde moons can survive farther out.",
    },
    Paper {
        title: "Exomoon habitability constrained by energy flux and orbital stability",
        authors: "Heller",
        year: 2012,
        venue: "",
        url: "https://arxiv.org/abs/1209.0050",
        summary: "Hill stability and the energy flux a moon receives together set where habitable moons can exist.",
    },
    Paper {
        title: "Exomoon habitability constrained by illumination and tidal heating",
        authors: "Heller & Barnes",
        year: 2013,
        venue: "Astrobiology 13, 18",
        url: "https://arxiv.org/abs/1209.5323",
        summary: "Tidal heating and light from the planet set an inner habitable edge around a giant planet.",
    },
    Paper {
        title: "Dynamical Effects on the Habitable Zone for Earth-like Exomoons",
        authors: "Forgan & Kipping",
        year: 2013,
        venue: "MNRAS",
        url: "https://arxiv.org/abs/1304.4377",
        summary: "A moon's habitable zone depends on its orbit around the planet, not only on its distance from the star.",
    },
    Paper {
        title: "Magnetic shielding of exomoons beyond the circumplanetary habitable edge",
        authors: "Heller & Zuluaga",
        year: 2013,
        venue: "",
        url: "https://arxiv.org/abs/1309.0811",
        summary: "Jupiter-like planets could shield close-in habitable moons with their magnetic field, but their radiation belts could also do harm.",
    },
    Paper {
        title: "The Effect of Planetary Illumination on Climate Modelling of Earthlike Exomoons",
        authors: "Forgan & Yotov",
        year: 2014,
        venue: "",
        url: "https://arxiv.org/abs/1404.4493",
        summary: "Light reflected and emitted by the planet changes a moon's climate.",
    },
    Paper {
        title: "Habitable Zones Around Main-Sequence Stars: Dependence on Planetary Mass",
        authors: "Kopparapu et al.",
        year: 2014,
        venue: "",
        url: "https://arxiv.org/abs/1404.5292",
        summary: "The habitable-zone limits used on this page, including an inner edge for worlds of 0.1 Earth masses.",
    },
    Paper {
        title: "Formation, Habitability, and Detection of Extrasolar Moons",
        authors: "Heller et al.",
        year: 2014,
        venue: "Astrobiology 14, 798",
        url: "https://arxiv.org/abs/1408.6164",
        summary: "Review: moons of 0.1–0.5 Earth masses could form, be habitable and be detectable.",
    },
    Paper {
        title: "Water ice lines and the formation of giant moons around super-Jovian planets",
        authors: "Heller & Pudritz",
        year: 2015,
        venue: "",
        url: "https://arxiv.org/abs/1410.5802",
        summary: "Moons with masses similar to Mars can form around planets heavier than Jupiter.",
    },
    Paper {
        title: "Exomoon Habitability and Tidal Evolution in Low-Mass Star Systems",
        authors: "Zollinger, Armstrong & Heller",
        year: 2017,
        venue: "",
        url: "https://arxiv.org/abs/1707.07040",
        summary: "Stars below about 0.2 solar masses cannot host habitable exomoons.",
    },
    Paper {
        title: "Exploring Kepler Giant Planets in the Habitable Zone",
        authors: "Hill et al.",
        year: 2018,
        venue: "ApJ 860, 67",
        url: "https://arxiv.org/abs/1805.03370",
        summary: "Estimates how many stars have a giant planet in the habitable zone: about 6.5% of G stars and 11.5% of K stars.",
    },
    Paper {
        title: "Orbital Stability of Exomoons and Submoons with Applications to Kepler 1625b-I",
        authors: "Rosario-Franco et al.",
        year: 2020,
        venue: "",
        url: "https://arxiv.org/abs/2005.06521",
        summary: "Moons stay stable out to about 0.40 of the planet's Hill radius, the limit used on this page.",
    },
    Paper {
        title: "An Exomoon Survey of 70 Cool Giant Exoplanets and the New Candidate Kepler-1708 b-i",
        authors: "Kipping et al.",
        year: 2022,
        venue: "Nature Astronomy",
        url: "https://arxiv.org/abs/2201.04643",
        summary: "Reports Kepler-1708 b-i, a disputed exomoon candidate around a cool giant planet.",
    },
    Paper {
        title: "Large exomoons unlikely around Kepler-1625 b and Kepler-1708 b",
        authors: "Heller & Hippke",
        year: 2024,
        venue: "Nature Astronomy",
        url: "https://doi.org/10.1038/s41550-023-02148-w",
        summary: "Argues that Kepler-1625 b-i and Kepler-1708 b-i are unlikely to be moons.",
    },
    Paper {
        title: "A Reply to: Large Exomoons unlikely around Kepler-1625 b and Kepler-1708 b",
        authors: "Kipping et al.",
        year: 2024,
        venue: "",
        url: "https://arxiv.org/abs/2401.10333",
        summary: "Reply: both exomoon candidates remain viable.",
    },
    Paper {
        title: "Tidally Torn: Why the Most Common Stars May Lack Large, Habitable-Zone Moons",
        authors: "Patel, Quarles, Weinberg & Cuntz",
        year: 2025,
        venue: "",
        url: "https://arxiv.org/abs/2511.03625",
        summary: "Earth-like planets in the habitable zones of red dwarfs are unlikely to keep large moons.",
    },
];

/// An external source link inside running text.
#[component]
pub fn PaperLink(href: &'static str, children: Children) -> impl IntoView {
    view! {
        <a class="exomoon-link" href=href target="_blank" rel="noopener noreferrer">
            {children()}
        </a>
    }
}

#[component]
pub fn ExomoonResearch() -> impl IntoView {
    view! {
        <section class="earth-like-panel exomoon-panel exomoon-research" aria-labelledby="exomoon-research-title">
            <h2 class="earth-like-panel__title" id="exomoon-research-title">
                "Further reading"
            </h2>

            <details class="exomoon-papers">
                <summary>{format!("All {} papers", PAPERS.len())}</summary>
                <ol class="exomoon-papers__list">
                    {PAPERS
                        .iter()
                        .map(|paper| {
                            let meta = if paper.venue.is_empty() {
                                format!("{} · {}", paper.authors, paper.year)
                            } else {
                                format!("{} · {}, {}", paper.authors, paper.year, paper.venue)
                            };
                            view! {
                                <li class="exomoon-paper-row">
                                    <a
                                        class="exomoon-paper-row__title"
                                        href=paper.url
                                        target="_blank"
                                        rel="noopener noreferrer"
                                    >
                                        {paper.title}
                                    </a>
                                    <span class="exomoon-paper-row__meta">{meta}</span>
                                    <span class="exomoon-paper-row__summary">{paper.summary}</span>
                                </li>
                            }
                        })
                        .collect_view()}
                </ol>
            </details>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::PAPERS;

    #[test]
    fn exomoon_papers_link_to_arxiv_or_doi() {
        assert!(PAPERS.iter().all(|paper| {
            paper.url.starts_with("https://arxiv.org/abs/")
                || paper.url.starts_with("https://doi.org/")
        }));
        assert!(PAPERS.iter().all(|paper| !paper.summary.trim().is_empty()));
    }
}
