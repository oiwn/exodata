use leptos::prelude::*;

use crate::i18n::*;
use crate::server::functions::HostHighlight;

#[component]
pub fn HostHighlightsSection(highlights: Vec<HostHighlight>) -> impl IntoView {
    if highlights.is_empty() {
        return view! { <div></div> }.into_any();
    }
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();
    let title = td!(locale, highlights.title);
    let facts = highlights
        .into_iter()
        .map(|highlight| host_fact(highlight, locale))
        .collect::<Vec<_>>();

    view! {
        <section class="host-highlights">
            <h2 class="host-highlights__title">{title}</h2>
            <ul class="host-highlights__list">
                {facts.into_iter().map(|fact| view! {
                    <li class="host-highlights__item">{fact}</li>
                }).collect::<Vec<_>>()}
            </ul>
        </section>
    }
    .into_any()
}

fn host_fact(highlight: HostHighlight, locale: Locale) -> AnyView {
    match highlight {
        HostHighlight::PlanetCountRank {
            planets,
            hosts_with_at_least,
        } => td!(
            locale,
            highlights.host_planet_count,
            count = planets,
            of = hosts_with_at_least
        )
        .into_any(),
        HostHighlight::DistancePercentile { percentile } => td!(
            locale,
            highlights.host_distance_percentile,
            percentile = percentile
        )
        .into_any(),
        HostHighlight::TemperaturePercentile { percentile } => td!(
            locale,
            highlights.host_temperature_percentile,
            percentile = percentile
        )
        .into_any(),
    }
}
