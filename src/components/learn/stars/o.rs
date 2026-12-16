use crate::components::learn::{
    LearnCatalog, LearnCount, LearnKind, LearnPage, LearnSection,
};

pub static PAGE: LearnPage = LearnPage {
    slug: "o",
    title: "O-type stars",
    description: "O-type stars are the hottest, most massive, and shortest-lived main-sequence stars. Learn their temperature, color, mass, lifetime, and planet-hosting prospects.",
    keywords: &[
        "O-type star",
        "spectral type O",
        "hot massive star",
        "stellar classification",
        "exoplanet host",
    ],
    kind: LearnKind::Star,
    intro: "O-type stars are the hottest and most massive stars on the main sequence, shining blue and living for only a few million years.",
    sections: &[
        LearnSection {
            heading: "At a glance",
            paragraphs: &[],
            bullets: &[
                "Effective temperature: roughly 30,000 K to more than 50,000 K.",
                "Color: blue, with most energy radiated in the ultraviolet.",
                "Typical mass: more than about 16 times the mass of the Sun.",
                "Main-sequence lifetime: a few million years, less than about ten million years.",
                "How common: extremely rare, making up only a tiny fraction of main-sequence stars.",
            ],
        },
        LearnSection {
            heading: "What an O-type star is like",
            paragraphs: &[
                "O-type stars are powered by rapid nuclear burning in massive cores, which makes them extremely luminous but uses up their fuel quickly. They spend only millions of years on the main sequence before ending their lives in powerful supernova explosions.",
                "Their strong ultraviolet radiation and intense stellar winds carve out and heat the surrounding gas and dust. Because they form in clusters and live such short lives, O stars are markers of recent star formation.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "Planets around O-type stars",
            paragraphs: &[
                "Confirmed planets around O-type main-sequence stars are extremely rare, and none is well established in this part of the catalog. Such stars are short-lived and flood their surroundings with intense ultraviolet radiation, while their rapid rotation and activity make precise planet searches difficult.",
                "Any planet that formed around an O star would have only a few million years to evolve before the star's violent death, and its atmosphere would be exposed to strong high-energy radiation. The live count above reports how many O-type host stars appear in the catalog.",
            ],
            bullets: &[],
        },
    ],
    count: LearnCount::StarClass("O"),
    catalog: LearnCatalog::StellarHosts {
        column: "st_spectype",
        value: "O",
    },
};
