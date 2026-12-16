use crate::components::learn::{
    LearnCatalog, LearnCount, LearnKind, LearnPage, LearnSection,
};

pub static PAGE: LearnPage = LearnPage {
    slug: "m",
    title: "M-type stars",
    description: "M-type stars are cool, low-mass red dwarfs and the most common stars in the galaxy. Learn their temperature, color, mass, lifetime, and planets.",
    keywords: &[
        "M-type star",
        "spectral type M",
        "red dwarf",
        "low-mass star",
        "exoplanet host",
    ],
    kind: LearnKind::Star,
    intro: "M-type stars are red dwarfs: the coolest and least massive main-sequence stars, and by far the most numerous stars in the galaxy.",
    sections: &[
        LearnSection {
            heading: "At a glance",
            paragraphs: &[],
            bullets: &[
                "Effective temperature: roughly 2,400 K to 3,700 K.",
                "Color: red-orange, with most of their radiation in the infrared.",
                "Typical mass: roughly 0.08 to 0.6 times the mass of the Sun.",
                "Main-sequence lifetime: tens of billions to trillions of years, far longer than the age of the universe for the lowest-mass stars.",
                "How common: the most common main-sequence stars, roughly three quarters of the total.",
            ],
        },
        LearnSection {
            heading: "What an M-type star is like",
            paragraphs: &[
                "M-type stars are small and faint, so their habitable zones lie much closer to the star than in the solar system. Planets there are likely to be tidally locked, with one side facing the star, and many M dwarfs show flares and strong activity when they are young.",
                "Their low luminosity makes them dim, but their abundance and long lifetimes make them the most common type of stellar environment for planets in the galaxy.",
            ],
            bullets: &[],
        },
        LearnSection {
            heading: "Planets around M-type stars",
            paragraphs: &[
                "M dwarfs are prolific planet hosts. Many known systems include small rocky planets, including Earth-sized and super-Earth worlds, as well as gas giants and multi-planet systems such as TRAPPIST-1.",
                "Small stellar size makes transits of small planets relatively deep, and the close habitable zone makes temperate planets easier to detect than around hotter stars. Stellar activity and tidal locking add complications for habitability, so each system needs careful study. The live count above reports how many M-type host stars appear in the catalog.",
            ],
            bullets: &[],
        },
    ],
    count: LearnCount::StarClass("M"),
    catalog: LearnCatalog::StellarHosts {
        column: "st_spectype",
        value: "M",
    },
};
