use crate::components::learn::{
    LearnCatalog, LearnCount, LearnKind, LearnPage, LearnSection,
};

pub static PAGE: LearnPage = LearnPage {
    slug: "b",
    title: "B-type stars",
    description: "B-type stars are hot, blue-white main-sequence stars more massive and shorter-lived than the Sun. Learn their temperature, color, mass, lifetime, and planets.",
    keywords: &[
        "B-type star",
        "spectral type B",
        "blue-white star",
        "massive star",
        "exoplanet host",
    ],
    kind: LearnKind::Star,
    intro: "B-type stars are hot, luminous blue-white stars that are more massive than the Sun and live for only tens of millions of years.",
    sections: &[
        LearnSection {
            heading: "At a glance",
            paragraphs: &[],
            bullets: &[
                "Effective temperature: roughly 10,000 K to 30,000 K.",
                "Color: blue-white, brighter in the blue and ultraviolet than the Sun.",
                "Typical mass: roughly 2 to 16 times the mass of the Sun.",
                "Main-sequence lifetime: roughly tens of millions of years.",
                "How common: rare, well under one percent of main-sequence stars.",
            ],
        },
        LearnSection {
            heading: "What a B-type star is like",
            paragraphs: &[
                "B-type stars burn hydrogen rapidly in massive cores and radiate much of their energy in the ultraviolet. They often rotate quickly and drive strong stellar winds that carry mass away from the surface.",
                "Because their lifetimes are short, B stars are typically found in young clusters and associations alongside gas and dust. They are much brighter than lower-mass stars, so they can be seen at large distances.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "Planets around B-type stars",
            paragraphs: &[
                "Confirmed planets around B-type stars are uncommon, but a small number of massive gas giants have been found, usually on close-in orbits. Finding them is difficult: the stars are bright, rapidly rotating, and hostile to planets that get too close.",
                "Strong ultraviolet radiation can strip and heat a planet's atmosphere, and the short lifetime of a B star leaves less time for planet formation and orbital evolution. The live count above reports how many B-type host stars appear in the catalog.",
            ],
            bullets: &[],
        },
    ],
    count: LearnCount::StarClass("B"),
    catalog: LearnCatalog::StellarHosts {
        column: "st_spectype",
        value: "B",
    },
};
