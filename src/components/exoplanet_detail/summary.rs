use leptos::prelude::*;
use leptos::serde_json::Value;
use leptos_router::components::A;

use super::format::{format_number, format_value};
use super::records::ProvenanceCell;
use crate::components::hint::{
    DistinctValuesCard, Hint, QualifierBadges, SourceRowsCard, SourceValueKind,
    distinct_groups, metadata_definition, source_rows, value_qualifiers,
};
use crate::metadata_helpers::encode_path_segment;
use crate::server::functions::{
    CategoricalFieldSummary, ExoplanetDetail, NumericFieldSummary,
    StableValueSummary,
};

#[component]
pub fn PlanetSummarySection(detail: ExoplanetDetail) -> impl IntoView {
    let selected = detail
        .selected_record_index
        .and_then(|index| detail.records.get(index))
        .cloned();
    let selected_record_index = detail.selected_record_index;
    let metadata = detail.metadata;
    let records = detail.records;
    let canonical = detail.canonical;
    let hostname = canonical.hostname;
    let hostname_definition = hostname
        .as_ref()
        .and_then(|summary| metadata_definition(&metadata, &summary.key));
    let discovery_method = canonical.discovery_method;
    let method_definition = discovery_method
        .as_ref()
        .and_then(|summary| metadata_definition(&metadata, &summary.key));
    let discovery_year = canonical.discovery_year;
    let year_definition = discovery_year
        .as_ref()
        .and_then(|summary| metadata_definition(&metadata, &summary.key));
    let numeric_cards = vec![
        canonical.orbital_period,
        canonical.semi_major_axis,
        canonical.radius,
        canonical.mass,
        canonical.density,
        canonical.equilibrium_temperature,
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();

    view! {
        <section class="planet-detail-section">
            <div class="planet-detail-section__header">
                <div>
                    <p class="planet-detail-section__eyebrow planet-detail-section__eyebrow--summary">"Canonical Summary"</p>
                    <h2 class="planet-detail-section__title">"Adopted planet values from the default parameter set"</h2>
                </div>
                <p class="planet-detail-section__description">
                    "Values come from the archive's default parameter set. Missing values stay missing. Ranges and counts describe all source rows."
                </p>
            </div>

            {match selected {
                Some(row) => view! {
                    <p>"Selected source: "<ProvenanceCell column="pl_refname".to_string() value=row["pl_refname"].clone() unit=String::new()/></p>
                }.into_any(),
                None => view! { <p>"No unique default parameter set is available. Source records remain below."</p> }.into_any(),
            }}

            <div class="planet-summary-grid">
                {hostname.map(|summary| view! {
                    <HostStarSummaryCard
                        summary=summary
                        records=records.clone()
                        field_definition=hostname_definition
                        selected_record_index=selected_record_index
                    />
                })}
                {discovery_method.map(|summary| view! {
                    <CategoricalSummaryCard
                        summary=summary
                        records=records.clone()
                        field_definition=method_definition
                        selected_record_index=selected_record_index
                    />
                })}
                {discovery_year.map(|summary| view! {
                    <StableSummaryCard
                        summary=summary
                        records=records.clone()
                        field_definition=year_definition
                        selected_record_index=selected_record_index
                    />
                })}
                {numeric_cards.into_iter().map(|summary| {
                    let definition = metadata_definition(&metadata, &summary.key);
                    view! {
                        <NumericSummaryCard
                            summary=summary
                            records=records.clone()
                            field_definition=definition
                            selected_record_index=selected_record_index
                        />
                    }
                }).collect::<Vec<_>>()}
            </div>
        </section>
    }
    .into_any()
}

fn range_text(disputed: bool, min: f64, max: f64) -> String {
    if disputed {
        format!("{} to {}", format_number(min), format_number(max))
    } else {
        "single adopted value".to_string()
    }
}

#[component]
fn NumericSummaryCard(
    summary: NumericFieldSummary,
    records: Vec<Value>,
    field_definition: Option<String>,
    selected_record_index: Option<usize>,
) -> impl IntoView {
    let primary = match summary.unit.as_deref() {
        Some(unit) if !unit.is_empty() => {
            format!("{} {unit}", format_number(summary.value))
        }
        _ => format_number(summary.value),
    };
    let unit = summary.unit.clone().unwrap_or_default();
    let range = range_text(summary.disputed, summary.min, summary.max);
    let evidence = format!(
        "{} values • {} distinct",
        summary.measurement_count, summary.distinct_count
    );
    let rows = source_rows(
        &records,
        &summary.key,
        "pl_refname",
        &unit,
        SourceValueKind::Numeric,
        selected_record_index,
    );
    let groups = distinct_groups(
        &records,
        &summary.key,
        "pl_refname",
        &unit,
        SourceValueKind::Numeric,
    );
    let selected = selected_record_index.and_then(|index| records.get(index));
    let qualifiers = value_qualifiers(&summary.key, selected);
    let label = summary.label.clone();
    let key = summary.key;
    let card_label = label.clone();
    let hint_label = label.clone();
    let term_label = label.clone();
    let distinct_label = label;
    let card_qualifiers = qualifiers.clone();
    let trigger = {
        let primary = primary.clone();
        move || view! { <span>{primary.clone()}</span> }
    };
    let evidence_trigger = {
        let evidence = evidence.clone();
        move || view! { <span>{evidence.clone()}</span> }
    };

    view! {
        <article class="planet-summary-card">
            <p class="planet-summary-card__label">{card_label}</p>
            <div class="planet-summary-card__value">
                <Hint label=hint_label trigger=trigger>
                    <SourceRowsCard
                        field_key=key
                        field_label=term_label
                        field_definition=field_definition
                        qualifiers=card_qualifiers
                        rows=rows
                        selected_record_index=selected_record_index
                        selection=None
                        unique_default=true
                    />
                </Hint>
            </div>
            <p class="planet-summary-card__body">{range}</p>
            <QualifierBadges qualifiers=qualifiers />
            // A <div>, not <p>: the hint card holds block elements, and a <p>
            // would be auto-closed by the browser, breaking hydration.
            <div class="planet-summary-card__meta">
                <Hint label=evidence.clone() trigger=evidence_trigger>
                    <DistinctValuesCard field_label=distinct_label groups=groups/>
                </Hint>
            </div>
        </article>
    }
}

#[component]
fn CategoricalSummaryCard(
    summary: CategoricalFieldSummary,
    records: Vec<Value>,
    field_definition: Option<String>,
    selected_record_index: Option<usize>,
) -> impl IntoView {
    let counts = summary
        .counts
        .iter()
        .map(|item| format!("{} ({})", item.value, item.count))
        .collect::<Vec<_>>()
        .join(", ");
    let total = summary.counts.iter().map(|item| item.count).sum::<usize>();
    let evidence =
        format!("{} values • {} distinct", total, summary.counts.len());
    let rows = source_rows(
        &records,
        &summary.key,
        "pl_refname",
        "",
        SourceValueKind::Categorical,
        selected_record_index,
    );
    let groups = distinct_groups(
        &records,
        &summary.key,
        "pl_refname",
        "",
        SourceValueKind::Categorical,
    );
    let selected = selected_record_index.and_then(|index| records.get(index));
    let qualifiers = value_qualifiers(&summary.key, selected);
    let label = summary.label.clone();
    let key = summary.key;
    let card_label = label.clone();
    let hint_label = label.clone();
    let term_label = label.clone();
    let distinct_label = label;
    let card_qualifiers = qualifiers.clone();
    let trigger = {
        let value = summary.value.clone();
        move || view! { <span>{value.clone()}</span> }
    };
    let evidence_trigger = {
        let evidence = evidence.clone();
        move || view! { <span>{evidence.clone()}</span> }
    };

    view! {
        <article class="planet-summary-card">
            <p class="planet-summary-card__label">{card_label}</p>
            <div class="planet-summary-card__value">
                <Hint label=hint_label trigger=trigger>
                    <SourceRowsCard
                        field_key=key
                        field_label=term_label
                        field_definition=field_definition
                        qualifiers=card_qualifiers
                        rows=rows
                        selected_record_index=selected_record_index
                        selection=None
                        unique_default=true
                    />
                </Hint>
            </div>
            <p class="planet-summary-card__body">
                {if summary.disputed {
                    "Multiple classifications reported"
                } else {
                    "Consistent across records"
                }}
            </p>
            <QualifierBadges qualifiers=qualifiers />
            <p class="planet-summary-card__meta">{counts}</p>
            // A <div>, not <p>: the hint card holds block elements, and a <p>
            // would be auto-closed by the browser, breaking hydration.
            <div class="planet-summary-card__meta">
                <Hint label=evidence.clone() trigger=evidence_trigger>
                    <DistinctValuesCard field_label=distinct_label groups=groups/>
                </Hint>
            </div>
        </article>
    }
}

#[component]
fn StableSummaryCard(
    summary: StableValueSummary,
    records: Vec<Value>,
    field_definition: Option<String>,
    selected_record_index: Option<usize>,
) -> impl IntoView {
    let unit = summary.unit.as_deref().unwrap_or("");
    let value = format_value(&summary.value, unit);
    let rows = source_rows(
        &records,
        &summary.key,
        "pl_refname",
        unit,
        SourceValueKind::Stable,
        selected_record_index,
    );
    let groups = distinct_groups(
        &records,
        &summary.key,
        "pl_refname",
        unit,
        SourceValueKind::Stable,
    );
    let total = groups.iter().map(|group| group.count).sum::<usize>();
    let evidence = format!("{} values • {} distinct", total, groups.len());
    let selected = selected_record_index.and_then(|index| records.get(index));
    let qualifiers = value_qualifiers(&summary.key, selected);
    let label = summary.label.clone();
    let key = summary.key;
    let card_label = label.clone();
    let hint_label = label.clone();
    let term_label = label.clone();
    let distinct_label = label;
    let card_qualifiers = qualifiers.clone();
    let value_for_trigger = value;
    let trigger = { move || view! { <span>{value_for_trigger.clone()}</span> } };
    let evidence_trigger = {
        let evidence = evidence.clone();
        move || view! { <span>{evidence.clone()}</span> }
    };

    view! {
        <article class="planet-summary-card">
            <p class="planet-summary-card__label">{card_label}</p>
            <div class="planet-summary-card__value">
                <Hint label=hint_label trigger=trigger>
                    <SourceRowsCard
                        field_key=key
                        field_label=term_label
                        field_definition=field_definition
                        qualifiers=card_qualifiers
                        rows=rows
                        selected_record_index=selected_record_index
                        selection=None
                        unique_default=true
                    />
                </Hint>
            </div>
            <p class="planet-summary-card__body">
                {if summary.disputed {
                    "Values disagree across records"
                } else {
                    "Stable across source rows"
                }}
            </p>
            <QualifierBadges qualifiers=qualifiers />
            // A <div>, not <p>: the hint card holds block elements, and a <p>
            // would be auto-closed by the browser, breaking hydration.
            <div class="planet-summary-card__meta">
                <Hint label=evidence.clone() trigger=evidence_trigger>
                    <DistinctValuesCard field_label=distinct_label groups=groups/>
                </Hint>
            </div>
        </article>
    }
}

#[component]
fn HostStarSummaryCard(
    summary: StableValueSummary,
    records: Vec<Value>,
    field_definition: Option<String>,
    selected_record_index: Option<usize>,
) -> impl IntoView {
    let label = summary.label.clone();
    let value = format_value(&summary.value, "");
    let href = summary
        .value
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|host| format!("/stellarhosts/{}", encode_path_segment(host)));
    let body = if summary.disputed {
        "Host names differ across records".to_string()
    } else {
        "Stable across source rows".to_string()
    };
    let rows = source_rows(
        &records,
        &summary.key,
        "pl_refname",
        "",
        SourceValueKind::Stable,
        selected_record_index,
    );
    let groups = distinct_groups(
        &records,
        &summary.key,
        "pl_refname",
        "",
        SourceValueKind::Stable,
    );
    let total = groups.iter().map(|group| group.count).sum::<usize>();
    let evidence = format!("{} values • {} distinct", total, groups.len());
    let selected = selected_record_index.and_then(|index| records.get(index));
    let qualifiers = value_qualifiers(&summary.key, selected);
    let key = summary.key;
    let card_label = label.clone();
    let hint_label = label.clone();
    let term_label = label.clone();
    let distinct_label = label;
    let card_qualifiers = qualifiers.clone();
    let trigger = { move || view! { <span>{value.clone()}</span> } };
    let evidence_trigger = {
        let evidence = evidence.clone();
        move || view! { <span>{evidence.clone()}</span> }
    };

    view! {
        <article class="planet-summary-card">
            <p class="planet-summary-card__label">{card_label}</p>
            <div class="planet-summary-card__value">
                <Hint label=hint_label trigger=trigger>
                    <SourceRowsCard
                        field_key=key
                        field_label=term_label
                        field_definition=field_definition
                        qualifiers=card_qualifiers
                        rows=rows
                        selected_record_index=selected_record_index
                        selection=None
                        unique_default=true
                    />
                </Hint>
            </div>
            <p class="planet-summary-card__body">{body}</p>
            <QualifierBadges qualifiers=qualifiers />
            // A <div>, not <p>: the hint card holds block elements, and a <p>
            // would be auto-closed by the browser, breaking hydration.
            <div class="planet-summary-card__meta">
                <Hint label=evidence.clone() trigger=evidence_trigger>
                    <DistinctValuesCard field_label=distinct_label groups=groups/>
                </Hint>
            </div>
            {href.map(|href| view! {
                <A
                    href=href
                    attr:class="planet-summary-card__arrow planet-summary-card__arrow--link"
                    attr:aria-label="Open host star profile"
                >
                    "→"
                </A>
            })}
        </article>
    }
}
