use crate::components::learn::{
    LearnCatalog, LearnCount, LearnKind, LearnPage, LearnSection,
};

pub static PAGE: LearnPage = LearnPage {
    slug: "g",
    title: "G-type stars",
    description: "G-type stars are yellow dwarf stars like the Sun. Learn their temperature, color, mass, lifetime, how common they are, and the planets found around them.",
    keywords: &[
        "G-type star",
        "spectral type G",
        "yellow dwarf",
        "Sun-like star",
        "exoplanet host",
    ],
    kind: LearnKind::Star,
    intro: "G-type stars are yellow dwarf stars, including the Sun, with stable, long-lived main-sequence lifetimes that make them well-studied planet hosts.",
    sections: &[
        LearnSection {
            heading: "At a glance",
            paragraphs: &[],
            bullets: &[
                "Effective temperature: roughly 5,200 K to 6,000 K; the Sun is about 5,800 K.",
                "Color: yellow, appearing white from space with a warm tint.",
                "Typical mass: roughly 0.8 to 1.1 times the mass of the Sun.",
                "Main-sequence lifetime: about ten billion years.",
                "How common: about 7 to 8% of main-sequence stars.",
            ],
        },
        LearnSection {
            heading: "What a G-type star is like",
            paragraphs: &[
                "The Sun is a G2V star, so G-type stars are the reference point for understanding planetary systems. They burn hydrogen steadily for billions of years and have relatively modest stellar activity compared with more massive or lower-mass stars.",
                "Their energy output puts the habitable zone at roughly the scale of Earth's orbit for a solar twin, farther out for brighter G stars and closer in for fainter ones.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "Planets around G-type stars",
            paragraphs: &[
                "G-type stars are among the best-studied planet hosts. The solar system's eight planets are the local reference, and confirmed exoplanets around G stars range from rocky super-Earths to gas giants, including both close-in and long-period orbits.",
                "Their brightness and relative stability make them favorable for transit surveys and radial velocity follow-up, and they are central targets in the search for temperate, possibly habitable worlds. The live count above reports how many G-type host stars appear in the catalog.",
            ],
            bullets: &[],
        },
    ],
    count: LearnCount::StarClass("G"),
    catalog: LearnCatalog::StellarHosts {
        column: "st_spectype",
        value: "G",
    },
};
