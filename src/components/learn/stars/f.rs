use crate::components::learn::{
    LearnCatalog, LearnCount, LearnKind, LearnPage, LearnSection,
};

pub static PAGE: LearnPage = LearnPage {
    slug: "f",
    title: "F-type stars",
    description: "F-type stars are yellow-white main-sequence stars somewhat hotter and more massive than the Sun. Learn their temperature, color, mass, lifetime, and planets.",
    keywords: &[
        "F-type star",
        "spectral type F",
        "yellow-white star",
        "stellar classification",
        "exoplanet host",
    ],
    kind: LearnKind::Star,
    intro: "F-type stars are yellow-white stars that are hotter and slightly more massive than the Sun, a few percent of all main-sequence stars.",
    sections: &[
        LearnSection {
            heading: "At a glance",
            paragraphs: &[],
            bullets: &[
                "Effective temperature: roughly 6,000 K to 7,500 K.",
                "Color: yellow-white, brighter and bluer than a G-type star.",
                "Typical mass: roughly 1.0 to 1.4 times the mass of the Sun.",
                "Main-sequence lifetime: roughly a few billion years.",
                "How common: relatively uncommon, about 3% of main-sequence stars.",
            ],
        },
        LearnSection {
            heading: "What an F-type star is like",
            paragraphs: &[
                "F-type stars are more luminous than the Sun and emit more ultraviolet light. They are still long-lived enough for planets to form and settle into stable orbits, but their main-sequence lifetimes are shorter than the Sun's.",
                "Their brighter output places the habitable zone farther from the star than in the solar system. Like G stars, many F stars are quiet enough for precise radial velocity and transit observations.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "Planets around F-type stars",
            paragraphs: &[
                "Many confirmed planets orbit F-type stars, including hot Jupiters, warm Neptunes, and giant planets on wider orbits. The stars' brightness makes them good targets for transit photometry and atmospheric follow-up.",
                "Higher ultraviolet flux and a shorter total lifetime may influence how hospitable temperate planets are, but F stars remain important hosts in the search for planetary systems. The live count above reports how many F-type host stars appear in the catalog.",
            ],
            bullets: &[],
        },
    ],
    count: LearnCount::StarClass("F"),
    catalog: LearnCatalog::StellarHosts {
        column: "st_spectype",
        value: "F",
    },
};
