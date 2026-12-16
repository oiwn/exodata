use crate::components::learn::{
    LearnCatalog, LearnCount, LearnKind, LearnPage, LearnSection,
};

pub static PAGE: LearnPage = LearnPage {
    slug: "astrometry",
    title: "Astrometry method",
    description: "How astrometry detects exoplanets by measuring the tiny orbital wobble of a host star's position on the sky, giving true masses and long-period orbits.",
    keywords: &[
        "astrometry method",
        "astrometric wobble",
        "stellar position",
        "exoplanet orbit",
        "true mass",
    ],
    kind: LearnKind::Method,
    intro: "Astrometry searches for the minute wobble of a host star's position on the sky caused by the gravitational pull of an orbiting planet.",
    sections: &[
        LearnSection {
            heading: "How it works",
            paragraphs: &[
                "As a planet orbits, the host star moves around the system's center of mass in a mirror-image orbit. Seen from Earth, that motion appears as a tiny change in the star's position relative to more distant reference stars.",
                "Precise repeated position measurements over years separate the star's normal proper motion and parallax from the small periodic reflex motion. The period of that wobble gives the orbital period, and its angular size combined with the distance and stellar mass gives the planet's mass and orbital inclination.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "What it finds",
            paragraphs: &[
                "Astrometry is most sensitive to massive planets on relatively wide orbits around nearby stars, where the star's positional wobble is largest. Because it measures the orbit in two dimensions on the sky, it can determine the orbital inclination and therefore the planet's true mass rather than a minimum mass.",
                "When combined with radial velocity measurements, astrometry can fully determine a planet's three-dimensional orbit and help break degeneracies between mass and inclination.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "Limits",
            paragraphs: &[],
            bullets: &[
                "The stellar reflex motion is extremely small, so it requires high-precision astrometric measurements over years from space or specialized ground-based instruments.",
                "Starspots, surface activity, and photocenter shifts in unresolved binary systems can produce false astrometric signals.",
                "Sensitivity favors massive planets at moderate to wide separations; low-mass planets close to their star are much harder to detect.",
                "Atmospheric distortion limits ground-based astrometry, and confirming a planet requires careful subtraction of proper motion and parallax.",
            ],
        },
    ],
    count: LearnCount::Method(&["Astrometry"]),
    catalog: LearnCatalog::Exoplanets {
        column: "discoverymethod",
        value: "Astrometry",
    },
};
