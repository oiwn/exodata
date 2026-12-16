use crate::components::learn::{
    LearnCatalog, LearnCount, LearnKind, LearnPage, LearnSection,
};

pub static PAGE: LearnPage = LearnPage {
    slug: "imaging",
    title: "Direct imaging method",
    description: "How direct imaging detects the light of giant exoplanets separated from their host stars, revealing young planets on wide orbits and their atmospheres.",
    keywords: &[
        "direct imaging",
        "exoplanet imaging",
        "coronagraph",
        "adaptive optics",
        "young giant planets",
    ],
    kind: LearnKind::Method,
    intro: "Direct imaging captures light from a planet itself, separated from the glare of its host star, instead of detecting the planet's effect on the star.",
    sections: &[
        LearnSection {
            heading: "How it works",
            paragraphs: &[
                "A star can be millions of times brighter than an orbiting planet, so direct imaging relies on adaptive optics to sharpen the image and a coronagraph or image-processing technique to suppress the starlight. Observations are usually made at infrared wavelengths, where young giant planets are relatively brighter.",
                "Images taken months or years apart reveal the planet's motion across the sky. If the companion moves with the host star's common proper motion and follows an orbit, it is confirmed as a bound planet rather than a distant background star.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "What it finds",
            paragraphs: &[
                "Direct imaging is best suited to young, massive planets on wide orbits, typically tens to hundreds of AU from their stars. Young planets still glow with heat left over from formation, making them detectable even though they are far from their star.",
                "The method measures a planet's brightness and color directly, which can constrain its temperature, composition, and atmosphere. It has also imaged disks and planetary-mass companions around nearby young stars.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "Limits",
            paragraphs: &[],
            bullets: &[
                "Small, old, or rocky planets are far too faint compared with their host stars to image with current instruments.",
                "Planets close to their star are hidden in the star's glare; direct imaging is limited to wide separations.",
                "Modeling a planet's mass from its brightness depends on the system's age and on uncertain evolutionary models.",
                "Confirming a bound planet requires repeated observations to rule out background stars and to detect orbital motion.",
            ],
        },
    ],
    count: LearnCount::Method(&["Imaging"]),
    catalog: LearnCatalog::Exoplanets {
        column: "discoverymethod",
        value: "Imaging",
    },
};
