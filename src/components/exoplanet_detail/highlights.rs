use leptos::prelude::*;

use crate::i18n::*;
use crate::server::functions::{HighlightMetric, PlanetHighlight};

#[component]
pub fn PlanetHighlightsSection(
    highlights: Vec<PlanetHighlight>,
) -> impl IntoView {
    if highlights.is_empty() {
        return view! { <div></div> }.into_any();
    }
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();
    let title = td!(locale, highlights.title);
    let facts = highlights
        .into_iter()
        .map(|highlight| planet_fact(highlight, locale))
        .collect::<Vec<_>>();

    view! {
        <section class="planet-highlights">
            <h2 class="planet-highlights__title">{title}</h2>
            <ul class="planet-highlights__list">
                {facts.into_iter().map(|fact| view! {
                    <li class="planet-highlights__item">{fact}</li>
                }).collect::<Vec<_>>()}
            </ul>
        </section>
    }
    .into_any()
}

fn planet_fact(highlight: PlanetHighlight, locale: Locale) -> AnyView {
    match highlight {
        PlanetHighlight::RankInSystem { metric, rank, of } => match metric {
            HighlightMetric::Radius => {
                td!(locale, highlights.planet_rank_radius, rank = rank, of = of)
                    .into_any()
            }
            HighlightMetric::Mass => {
                td!(locale, highlights.planet_rank_mass, rank = rank, of = of)
                    .into_any()
            }
            HighlightMetric::OrbitalPeriod => {
                td!(locale, highlights.planet_rank_period, rank = rank, of = of)
                    .into_any()
            }
            HighlightMetric::EquilibriumTemperature => td!(
                locale,
                highlights.planet_rank_temperature,
                rank = rank,
                of = of
            )
            .into_any(),
        },
        PlanetHighlight::CatalogPercentile { metric, percentile } => match metric
        {
            HighlightMetric::Radius => td!(
                locale,
                highlights.planet_percentile_radius,
                percentile = percentile
            )
            .into_any(),
            HighlightMetric::Mass => td!(
                locale,
                highlights.planet_percentile_mass,
                percentile = percentile
            )
            .into_any(),
            HighlightMetric::OrbitalPeriod => td!(
                locale,
                highlights.planet_percentile_period,
                percentile = percentile
            )
            .into_any(),
            HighlightMetric::EquilibriumTemperature => td!(
                locale,
                highlights.planet_percentile_temperature,
                percentile = percentile
            )
            .into_any(),
        },
        PlanetHighlight::DiscoveryCohort {
            method,
            year,
            count,
        } => td!(
            locale,
            highlights.planet_discovery_cohort,
            method = method,
            year = year,
            count = count
        )
        .into_any(),
        PlanetHighlight::SizeClass { class } => {
            let label = localized_size_class(&class, locale);
            td!(locale, highlights.planet_size_class, class = label).into_any()
        }
    }
}

fn localized_size_class(class: &str, locale: Locale) -> String {
    match class {
        "Sub-Earth" => td_string!(locale, home.planet_size_sub_earth).to_string(),
        "Earth-like" => {
            td_string!(locale, home.planet_size_earth_like).to_string()
        }
        "Super-Earth" => {
            td_string!(locale, home.planet_size_super_earth).to_string()
        }
        "Neptune-like" => {
            td_string!(locale, home.planet_size_neptune_like).to_string()
        }
        "Jupiter-like" => {
            td_string!(locale, home.planet_size_jupiter_like).to_string()
        }
        other => other.to_string(),
    }
}
