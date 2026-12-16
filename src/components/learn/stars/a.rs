use crate::components::learn::{
    LearnCatalog, LearnCount, LearnKind, LearnPage, LearnSection,
};

pub static PAGE: LearnPage = LearnPage {
    slug: "a",
    title: "A-type stars",
    description: "A-type stars are white main-sequence stars hotter and more massive than the Sun. Learn their temperature, color, mass, lifetime, and known planets.",
    keywords: &[
        "A-type star",
        "spectral type A",
        "white star",
        "stellar classification",
        "exoplanet host",
    ],
    kind: LearnKind::Star,
    intro: "A-type stars are white, moderately hot main-sequence stars, typically a little more massive than the Sun and useful laboratories for studying young planetary systems.",
    sections: &[
        LearnSection {
            heading: "At a glance",
            paragraphs: &[],
            bullets: &[
                "Effective temperature: roughly 7,500 K to 10,000 K.",
                "Color: white, with a noticeable blue tint at the hotter end of the class.",
                "Typical mass: roughly 1.4 to 2.1 times the mass of the Sun.",
                "Main-sequence lifetime: a few hundred million to about two billion years.",
                "How common: uncommon, less than one percent of main-sequence stars.",
            ],
        },
        LearnSection {
            heading: "What an A-type star is like",
            paragraphs: &[
                "A-type stars are hotter and more luminous than the Sun and often rotate rapidly. Their strong radiation field and relatively short lives mean their planets develop in a different environment from planets around cooler dwarf stars.",
                "Many A-type stars are surrounded by debris disks of dust, and some host planets detected by transit, radial velocity, or direct imaging. Rapid rotation broadens their spectral lines, which can make radial velocity measurements harder.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "Planets around A-type stars",
            paragraphs: &[
                "Most known planets around A-type stars are massive gas giants, including close-in hot Jupiters and young planets imaged at wide separations. Their stronger ultraviolet output pushes the habitable zone farther out than in the solar system.",
                "Because A stars are bright and short-lived compared with the Sun, they are especially useful for studying how planets form and evolve around more massive stars. The live count above reports how many A-type host stars appear in the catalog.",
            ],
            bullets: &[],
        },
    ],
    count: LearnCount::StarClass("A"),
    catalog: LearnCatalog::StellarHosts {
        column: "st_spectype",
        value: "A",
    },
};
