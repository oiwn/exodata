use leptos::prelude::*;
use leptos_router::LazyRoute;
use leptos_router::components::A;
use leptos_router::lazy_route;

use super::{LearnMeta, LearnTotals};
use crate::i18n::*;
use crate::locale::localized_path;
use crate::metadata_helpers::encode_path_segment;
use crate::server::functions::{
    WorldHighlight, WorldRule, WorldTarget, get_stats,
};

pub fn rule_label(rule: WorldRule) -> &'static str {
    match rule {
        WorldRule::PulsarTiming => "Pulsar-timing planets",
        WorldRule::MostPlanets => "Host with most planets",
        WorldRule::Circumbinary => "Circumbinary system",
        WorldRule::Nearest => "Nearest system",
        WorldRule::Hottest => "Hottest planet",
        WorldRule::Largest => "Largest planet",
    }
}

pub fn rule_sentence(rule: WorldRule) -> &'static str {
    match rule {
        WorldRule::PulsarTiming => {
            "A planet found by measuring tiny timing shifts in the regular pulses of a rapidly spinning pulsar."
        }
        WorldRule::MostPlanets => {
            "The host star with the largest number of confirmed planets in the catalog."
        }
        WorldRule::Circumbinary => {
            "The richest system with more than one star, where planets orbit two suns together."
        }
        WorldRule::Nearest => {
            "The planetary system closest to Earth by measured distance."
        }
        WorldRule::Hottest => {
            "The planet with the highest equilibrium temperature in the catalog."
        }
        WorldRule::Largest => {
            "The planet with the largest measured radius in the catalog."
        }
    }
}

fn rule_symbol(rule: WorldRule) -> &'static str {
    match rule {
        WorldRule::PulsarTiming => "◉",
        WorldRule::MostPlanets => "⊛",
        WorldRule::Circumbinary => "☉☉",
        WorldRule::Nearest => "◎",
        WorldRule::Hottest => "✺",
        WorldRule::Largest => "⬤",
    }
}

pub fn world_href(highlight: &WorldHighlight, locale: Locale) -> String {
    let path = match highlight.target {
        WorldTarget::Exoplanet => {
            format!("/exoplanets/{}", encode_path_segment(&highlight.name))
        }
        WorldTarget::StellarHost => {
            format!("/stellarhosts/{}", encode_path_segment(&highlight.name))
        }
    };
    localized_path(&path, locale)
}

#[component]
pub fn WorldCard(
    highlight: WorldHighlight,
    #[prop(default = use_i18n().get_locale_untracked())] locale: Locale,
    #[prop(optional)] sentence: bool,
) -> impl IntoView {
    let href = world_href(&highlight, locale);
    let rule = highlight.rule;
    view! {
        <A href=href attr:class="world-card">
            <span class="world-card__symbol" aria-hidden="true">
                {rule_symbol(rule)}
            </span>
            <div class="world-card__body">
                <span class="world-card__rule">{rule_label(rule)}</span>
                <h3 class="world-card__name">{highlight.name}</h3>
                {sentence.then(|| view! {
                    <p class="world-card__sentence">{rule_sentence(rule)}</p>
                })}
                <span class="world-card__value">{highlight.value}</span>
            </div>
        </A>
    }
}

#[component]
pub fn WorldCards(
    highlights: Vec<WorldHighlight>,
    #[prop(default = use_i18n().get_locale_untracked())] locale: Locale,
    #[prop(optional)] sentence: bool,
) -> impl IntoView {
    view! {
        <>
            {highlights
                .into_iter()
                .map(|highlight| view! {
                    <WorldCard highlight=highlight locale sentence=sentence/>
                })
                .collect::<Vec<_>>()}
        </>
    }
}

#[derive(Clone)]
pub struct LearnWorldsLazy;

#[lazy_route]
impl LazyRoute for LearnWorldsLazy {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! { <LearnWorldsPage/> }.into_any()
    }
}

#[component]
pub fn LearnWorldsPage() -> impl IntoView {
    let i18n = use_i18n();
    let locale = i18n.get_locale_untracked();
    let stats_resource =
        Resource::new(move || (), move |_| async move { get_stats().await });

    view! {
        <LearnMeta
            title="Interesting worlds"
            description="Notable exoplanet records picked from the catalog: pulsar-timing planets, the richest planetary system, a circumbinary planet, the nearest system, and the hottest and largest planets."
            path="/learn/worlds"
            locale
        />

        <div class="learn-page">
            <div class="learn-page__container learn-page__container--wide">
                <header class="learn-hero">
                    <p class="learn-eyebrow">{t_string!(i18n, learn.title)}</p>
                    <h1 class="learn-hero__title">
                        {t_string!(i18n, learn.home_worlds_title)}
                    </h1>
                    <p class="learn-lead">
                        "Some records in the catalog stand out because of how they were found or where they sit in their systems. Each card below links to the live detail page for the selected planet or host star."
                    </p>
                    <LearnTotals/>
                </header>

                <section class="learn-section">
                    <Suspense fallback=|| view! {
                        <p class="learn-count">"Loading notable worlds…"</p>
                    }>
                        {move || {
                            stats_resource
                                .get()
                                .map(|result| match result {
                                    Ok(stats) => view! {
                                        <div class="worlds-grid">
                                            <WorldCards highlights=stats.worlds locale sentence=true/>
                                        </div>
                                    }
                                    .into_any(),
                                    Err(_) => view! {
                                        <p class="learn-count">
                                            "Notable worlds are temporarily unavailable."
                                        </p>
                                    }
                                    .into_any(),
                                })
                        }}
                    </Suspense>
                </section>

                <p class="learn-back">
                    <A href=localized_path("/learn", locale) attr:class="learn-back__link">
                        "← "
                        {t_string!(i18n, learn.back_to_learn)}
                    </A>
                </p>
            </div>
        </div>
    }
}
