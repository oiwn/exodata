use crate::components::learn::{
    LearnCatalog, LearnCount, LearnKind, LearnPage, LearnSection,
};

pub static PAGE: LearnPage = LearnPage {
    slug: "microlensing",
    title: "Microlensing method",
    description: "How gravitational microlensing uses the gravity of a foreground star and its planet as a temporary natural lens to reveal distant planets.",
    keywords: &[
        "microlensing method",
        "gravitational lensing",
        "exoplanet microlensing",
        "cold planets",
        "distant planets",
    ],
    kind: LearnKind::Method,
    intro: "Microlensing detects a planet through its gravitational effect on light from a more distant background star, rather than by observing the planet or its host directly.",
    sections: &[
        LearnSection {
            heading: "How it works",
            paragraphs: &[
                "When a foreground star passes almost directly in front of a background star, the foreground star's gravity bends and magnifies the background starlight. The source appears to brighten over weeks and then fade as the alignment passes.",
                "If the foreground star has a planet, the planet's gravity can add a short, distinctive spike or wiggle to the light curve lasting hours to days. Modeling that anomaly reveals the planet-to-star mass ratio and the projected separation in the plane of the sky.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "What it finds",
            paragraphs: &[
                "Microlensing is especially useful for finding planets at wide separations, where radial velocity and transit surveys are less sensitive. It can discover cold gas giants and lower-mass planets on orbits of roughly an AU or more around distant stars.",
                "Because the host star does not need to be bright, microlensing can probe planets around faint or distant stars in crowded fields toward the galactic bulge. It has also found planets in binary-star systems and placed statistical constraints on how common planets are.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "Limits",
            paragraphs: &[],
            bullets: &[
                "The alignment must be extremely close, so events are rare and require monitoring millions of stars to catch a sample.",
                "A microlensing event is a one-time alignment; the same planet cannot be observed again by the same method.",
                "The brief planetary anomaly requires rapid, dense photometric follow-up, often from a network of telescopes.",
                "The lens star is usually far away and faint, so its properties and the planet's true mass often rely on statistical or model assumptions.",
            ],
        },
    ],
    count: LearnCount::Method(&["Microlensing"]),
    catalog: LearnCatalog::Exoplanets {
        column: "discoverymethod",
        value: "Microlensing",
    },
};
