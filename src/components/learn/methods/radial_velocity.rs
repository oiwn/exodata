use crate::components::learn::{
    LearnCatalog, LearnCount, LearnKind, LearnPage, LearnSection,
};

pub static PAGE: LearnPage = LearnPage {
    slug: "radial-velocity",
    title: "Radial velocity method",
    description: "How the radial velocity method detects exoplanets through the tiny line-of-sight wobble of a host star, measuring orbital periods and minimum planet masses.",
    keywords: &[
        "radial velocity method",
        "Doppler spectroscopy",
        "stellar wobble",
        "minimum mass",
        "exoplanet detection",
    ],
    kind: LearnKind::Method,
    intro: "The radial velocity method measures the tiny motion of a host star along the line of sight caused by the gravitational pull of an orbiting planet.",
    sections: &[
        LearnSection {
            heading: "How it works",
            paragraphs: &[
                "A star and its planet orbit their common center of mass. As the star moves toward and away from Earth, its spectrum shifts slightly toward the blue and red because of the Doppler effect. High-resolution spectrographs track these shifts in the star's spectral lines over many nights.",
                "The period of the repeating velocity signal is the planet's orbital period. The amplitude of the star's wobble depends on the planet's mass, the star's mass, and the orbital separation. The shape of the velocity curve also reveals orbital eccentricity.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "What it finds",
            paragraphs: &[
                "Radial velocity is most sensitive to massive planets on relatively close orbits, where the star's wobble is largest. It discovered many of the first hot Jupiters and remains a standard way to measure masses for giant planets and lower-mass worlds.",
                "The method does not require a transit, so it can find planets in orbits that never cross their star. For a transiting planet, the known inclination lets radial velocity measurements determine the true mass; otherwise the result is a minimum mass of roughly the planet's mass times the sine of the unknown inclination.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "Limits",
            paragraphs: &[],
            bullets: &[
                "The star's velocity amplitude becomes smaller for low-mass planets and for wider orbits, so Earth-sized planets in long orbits are extremely difficult to detect.",
                "Stellar activity such as spots, pulsations, and convective motions can produce Doppler signals that mimic or mask a planet.",
                "The unknown orbital inclination means the measured mass is only a lower limit unless the system is also observed transiting or by astrometry.",
                "Long-period planets need years or decades of systematic observations to cover a full orbit.",
            ],
        },
    ],
    count: LearnCount::Method(&["Radial Velocity"]),
    catalog: LearnCatalog::Exoplanets {
        column: "discoverymethod",
        value: "Radial Velocity",
    },
};
