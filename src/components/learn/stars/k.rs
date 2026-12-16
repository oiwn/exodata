use crate::components::learn::{
    LearnCatalog, LearnCount, LearnKind, LearnPage, LearnSection,
};

pub static PAGE: LearnPage = LearnPage {
    slug: "k",
    title: "K-type stars",
    description: "K-type stars are orange dwarf stars cooler and less massive than the Sun but longer-lived. Learn their temperature, color, mass, lifetime, and planets.",
    keywords: &[
        "K-type star",
        "spectral type K",
        "orange dwarf",
        "stellar classification",
        "exoplanet host",
    ],
    kind: LearnKind::Star,
    intro: "K-type stars are orange dwarfs: cooler, less massive, and longer-lived than the Sun, and common enough to be important targets in the search for planets.",
    sections: &[
        LearnSection {
            heading: "At a glance",
            paragraphs: &[],
            bullets: &[
                "Effective temperature: roughly 3,700 K to 5,200 K.",
                "Color: orange, visibly warmer in tone than a G-type star.",
                "Typical mass: roughly 0.6 to 0.9 times the mass of the Sun.",
                "Main-sequence lifetime: tens of billions of years, several times longer than the Sun's.",
                "How common: about 12% of main-sequence stars, roughly one in eight.",
            ],
        },
        LearnSection {
            heading: "What a K-type star is like",
            paragraphs: &[
                "K-type stars burn their hydrogen more slowly than the Sun, so they last much longer and are generally less luminous. Their lower mass and slower evolution also make them comparatively quiet and stable over long timescales.",
                "Because they are cooler than the Sun, their habitable zones lie closer to the star. Their smaller size also makes transits by Earth-sized planets deeper and easier to measure than around larger stars.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "Planets around K-type stars",
            paragraphs: &[
                "K-type stars host a broad range of confirmed planets, from super-Earths and Neptunes to gas giants. They are abundant and relatively easy to study, so they appear frequently among planet-hosting stars discovered by transit and radial velocity surveys.",
                "Their long lifetimes and relatively moderate radiation make K dwarfs attractive targets for studying temperate planets and long-term planetary evolution. The live count above reports how many K-type host stars appear in the catalog.",
            ],
            bullets: &[],
        },
    ],
    count: LearnCount::StarClass("K"),
    catalog: LearnCatalog::StellarHosts {
        column: "st_spectype",
        value: "K",
    },
};
