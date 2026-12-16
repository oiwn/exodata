use crate::components::learn::{
    LearnCatalog, LearnCount, LearnKind, LearnPage, LearnSection,
};

pub static PAGE: LearnPage = LearnPage {
    slug: "transit",
    title: "Transit method",
    description: "How the transit method finds exoplanets: a planet crossing in front of its star dims the starlight, revealing its radius and orbital period.",
    keywords: &[
        "transit method",
        "exoplanet transit",
        "transit photometry",
        "planet radius",
        "light curve",
    ],
    kind: LearnKind::Method,
    intro: "The transit method looks for the small, periodic drop in a star's brightness when an orbiting planet crosses the line of sight between the star and the observer.",
    sections: &[
        LearnSection {
            heading: "How it works",
            paragraphs: &[
                "A transit happens when a planet's orbit is seen nearly edge-on. The planet passes in front of the stellar disk once per orbit, blocking a fraction of the star's light. A telescope monitors the star's brightness over time and records a light curve with a shallow, repeating dip.",
                "The depth of the dip depends mainly on the ratio of the planet's radius to the star's radius. Repeated dips measure the orbital period, and the duration and shape of the transit contain information about the orbit and the stellar disk.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "What it finds",
            paragraphs: &[
                "Transit surveys are especially good at measuring planet sizes. When the host star's radius is known, the transit depth gives the planet's radius, usually compared in Earth radii. Combining transits with radial velocity measurements adds a mass and therefore a bulk density.",
                "Because only a small fraction of orbits are aligned with the observer, transits are easiest to detect for planets on close-in orbits. Space-based transit surveys have found many hot Jupiters, Neptunes, super-Earths, and Earth-sized planets around bright stars.",
                "Transits also open the door to follow-up work. Variations in transit arrival times can reveal gravitational interactions with other planets, and starlight passing through a planet's atmosphere during transit can be used to study its composition.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "Limits",
            paragraphs: &[],
            bullets: &[
                "The orbit must be aligned closely enough for the planet to cross the stellar disk; most planets do not transit their star as seen from Earth.",
                "A shallow dip can be imitated by a grazing eclipsing binary, a blended background system, or starspots. Candidate transits need confirming observations.",
                "Transits measure radius rather than mass directly, and the planet's true mass depends on additional radial velocity or timing measurements.",
                "Long-period planets produce rare transits, so they require long, uninterrupted monitoring to find and confirm.",
            ],
        },
    ],
    count: LearnCount::Method(&["Transit"]),
    catalog: LearnCatalog::Exoplanets {
        column: "discoverymethod",
        value: "Transit",
    },
};
