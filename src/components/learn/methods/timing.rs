use crate::components::learn::{
    LearnCatalog, LearnCount, LearnKind, LearnPage, LearnSection,
};

pub static PAGE: LearnPage = LearnPage {
    slug: "timing",
    title: "Timing methods",
    description: "How timing methods detect exoplanets through small changes in the arrival times of pulsar pulses, eclipses, stellar pulsations, or planetary transits.",
    keywords: &[
        "timing method",
        "pulsar timing",
        "transit timing variations",
        "eclipse timing",
        "pulsation timing",
    ],
    kind: LearnKind::Method,
    intro: "Timing methods find planets by measuring small periodic changes in the times of regular astronomical events, such as pulsar pulses, eclipses, stellar pulsations, or transits.",
    sections: &[
        LearnSection {
            heading: "How it works",
            paragraphs: &[
                "Some astronomical sources behave like clocks: rapidly spinning pulsars emit pulses at remarkably regular intervals, eclipsing binaries dim on schedule, and pulsating stars vary periodically. A planet orbiting such a source makes it move around the system's center of mass, changing the distance the signal travels or the timing of the events.",
                "Those changes appear as a periodic advance or delay in arrival times. Variations in transit or eclipse times can also arise when a planet's gravity perturbs another planet's orbit. Modeling the timing signal gives orbital periods and, with assumptions about the clock and geometry, masses and orbital configurations.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "What it finds",
            paragraphs: &[
                "Pulsar timing produced the first confirmed exoplanets, found around a millisecond pulsar, and remains sensitive to planets around compact stars. Eclipse timing can reveal circumbinary planets orbiting two stars and other planets in binary systems through the light-travel-time effect.",
                "Transit timing variations measure the gravitational tugs between planets in multi-planet systems. They can reveal additional planets that do not transit and can constrain planet masses when radial velocity measurements are difficult.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "Limits",
            paragraphs: &[],
            bullets: &[
                "The clock must be measured with very high precision over a long baseline, often years of observations.",
                "Only systems with suitable regular timing signals are accessible, so timing methods sample special kinds of host stars and geometries.",
                "Stellar activity, starspots, pulsation changes, binary companions, and instrumental timing errors can mimic or mask a planetary signal.",
                "The resulting masses and orbits often depend on modeling assumptions, and the number of confirmed timing detections is much smaller than for transit or radial velocity surveys.",
            ],
        },
    ],
    count: LearnCount::Method(&[
        "Pulsar Timing",
        "Eclipse Timing Variations",
        "Transit Timing Variations",
        "Pulsation Timing Variations",
    ]),
    catalog: LearnCatalog::Exoplanets {
        column: "discoverymethod",
        value: "Timing",
    },
};
