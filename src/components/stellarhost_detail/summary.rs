use std::collections::HashMap;

use leptos::prelude::*;

use super::format::{
    format_json_value, format_number, format_numeric_primary, host_reference_key,
};
use super::provenance::ProvenanceCell;
use crate::components::hint::{
    DistinctValuesCard, Hint, QualifierBadges, SourceRowsCard, SourceValueKind,
    distinct_groups, metadata_definition, source_rows, value_qualifiers,
};
use crate::server::functions::{
    CategoricalFieldSummary, HostRecordSelection, NumericFieldSummary,
    StableValueSummary, StellarHostDetail,
};
use exo_types::metadata::ColumnMetadata;

#[component]
pub fn CanonicalSummarySection(host: StellarHostDetail) -> impl IntoView {
    let selected = host
        .selected_record_index
        .and_then(|index| host.records.get(index))
        .cloned();
    let metadata = host.metadata;
    let primary_cards = vec![
        host.star.teff.clone(),
        host.star.mass.clone(),
        host.star.radius.clone(),
        host.star.age.clone(),
        host.star.luminosity.clone(),
        host.star.metallicity.clone(),
        host.star.logg.clone(),
        host.system.distance.clone(),
        host.system.parallax.clone(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    let spectype = host.star.spectype.clone();
    let spectype_definition = field_definition(&metadata, spectype.as_ref());
    let system_stables = [
        host.system.planet_count.clone(),
        host.system.star_count.clone(),
        host.system.moon_count.clone(),
    ];
    let system_stables = system_stables
        .into_iter()
        .flatten()
        .map(|summary| {
            let definition = metadata_definition(&metadata, &summary.key);
            (summary, definition)
        })
        .collect::<Vec<_>>();
    let selected_record_index = host.selected_record_index;
    let records = host.records;
    let selection = host.star.selection;

    view! {
        <section class="host-detail-section">
            <div class="host-detail-section__header">
                <div>
                    <p class="host-detail-section__eyebrow host-detail-section__eyebrow--summary">"Canonical Summary"</p>
                    <h2 class="host-detail-section__title">"Adopted host values from one source row"</h2>
                </div>
                <p class="host-detail-section__description host-detail-section__description--summary">
                    "Values come from the row with the most populated summary measurements. Missing values stay missing. Ranges and counts describe all source rows."
                </p>
            </div>

            {match selected {
                Some(row) => view! {
                    <p class="host-detail-section__source">"Stellar source: "<ProvenanceCell column="st_refname".to_string() value=row["st_refname"].clone()/>
                        " • System source: "<ProvenanceCell column="sy_refname".to_string() value=row["sy_refname"].clone()/></p>
                }.into_any(),
                None => view! { <p class="host-detail-section__source">"No source row contains usable summary measurements."</p> }.into_any(),
            }}

            <div class="host-detail-summary-grid">
                {primary_cards.into_iter().map(|summary| {
                    let definition = metadata_definition(&metadata, &summary.key);
                    view! {
                        <NumericSummaryCard
                            summary=summary
                            records=records.clone()
                            field_definition=definition
                            selected_record_index=selected_record_index
                            selection=selection.clone()
                        />
                    }
                }).collect::<Vec<_>>()}
                {spectype.map(|summary| view! {
                    <CategoricalSummaryCard
                        summary=summary
                        records=records.clone()
                        field_definition=spectype_definition
                        selected_record_index=selected_record_index
                        selection=selection.clone()
                    />
                })}
                {system_stables.into_iter().map(|(summary, definition)| view! {
                    <StableSummaryCard
                        summary=summary
                        records=records.clone()
                        field_definition=definition
                        selected_record_index=selected_record_index
                        selection=selection.clone()
                    />
                }).collect::<Vec<_>>()}
            </div>
        </section>
    }
    .into_any()
}

fn field_definition(
    metadata: &HashMap<String, ColumnMetadata>,
    summary: Option<&CategoricalFieldSummary>,
) -> Option<String> {
    summary.and_then(|summary| metadata_definition(metadata, &summary.key))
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
    records: Vec<leptos::serde_json::Value>,
    field_definition: Option<String>,
    selected_record_index: Option<usize>,
    selection: Option<HostRecordSelection>,
) -> impl IntoView {
    let primary = format_numeric_primary(&summary);
    let unit = summary.unit.clone().unwrap_or_default();
    let range = range_text(summary.disputed, summary.min, summary.max);
    let evidence = format!(
        "{} values • {} distinct",
        summary.measurement_count, summary.distinct_count
    );
    let reference_key = host_reference_key(&summary.key);
    let rows = source_rows(
        &records,
        &summary.key,
        reference_key,
        &unit,
        SourceValueKind::Numeric,
        selected_record_index,
    );
    let groups = distinct_groups(
        &records,
        &summary.key,
        reference_key,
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
    let evidence_label = evidence.clone();
    let trigger = move || {
        let primary = primary.clone();
        view! { <span>{primary}</span> }
    };
    let evidence_trigger = {
        let evidence = evidence.clone();
        move || view! { <span>{evidence.clone()}</span> }
    };

    view! {
        <article class="host-detail-card">
            <p class="host-detail-card__label">{card_label}</p>
            <div class="host-detail-card__value">
                <Hint label=hint_label trigger=trigger>
                    <SourceRowsCard
                        field_key=key
                        field_label=term_label
                        field_definition=field_definition
                        qualifiers=card_qualifiers
                        rows=rows
                        selected_record_index=selected_record_index
                        selection=selection
                    />
                </Hint>
            </div>
            <p class="host-detail-card__body">{range}</p>
            <QualifierBadges qualifiers=qualifiers />
            // A <div>, not <p>: the hint card holds block elements, and a <p>
            // would be auto-closed by the browser, breaking hydration.
            <div class="host-detail-card__meta">
                <Hint label=evidence_label trigger=evidence_trigger>
                    <DistinctValuesCard field_label=distinct_label groups=groups/>
                </Hint>
            </div>
        </article>
    }
}

#[component]
fn CategoricalSummaryCard(
    summary: CategoricalFieldSummary,
    records: Vec<leptos::serde_json::Value>,
    field_definition: Option<String>,
    selected_record_index: Option<usize>,
    selection: Option<HostRecordSelection>,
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
    let reference_key = host_reference_key(&summary.key);
    let rows = source_rows(
        &records,
        &summary.key,
        reference_key,
        "",
        SourceValueKind::Categorical,
        selected_record_index,
    );
    let groups = distinct_groups(
        &records,
        &summary.key,
        reference_key,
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
    let value_for_trigger = summary.value.clone();
    let evidence_label = evidence.clone();
    let trigger = move || view! { <span>{value_for_trigger.clone()}</span> };
    let evidence_trigger = {
        let evidence = evidence.clone();
        move || view! { <span>{evidence.clone()}</span> }
    };

    view! {
        <article class="host-detail-card">
            <p class="host-detail-card__label">{card_label}</p>
            <div class="host-detail-card__value">
                <Hint label=hint_label trigger=trigger>
                    <SourceRowsCard
                        field_key=key
                        field_label=term_label
                        field_definition=field_definition
                        qualifiers=card_qualifiers
                        rows=rows
                        selected_record_index=selected_record_index
                        selection=selection
                    />
                </Hint>
            </div>
            <p class="host-detail-card__body">
                {if summary.disputed { "Multiple classifications reported" } else { "Consistent across records" }}
            </p>
            <QualifierBadges qualifiers=qualifiers />
            <p class="host-detail-card__meta">{counts}</p>
            // A <div>, not <p>: the hint card holds block elements, and a <p>
            // would be auto-closed by the browser, breaking hydration.
            <div class="host-detail-card__meta">
                <Hint label=evidence_label trigger=evidence_trigger>
                    <DistinctValuesCard field_label=distinct_label groups=groups/>
                </Hint>
            </div>
        </article>
    }
}

#[component]
fn StableSummaryCard(
    summary: StableValueSummary,
    records: Vec<leptos::serde_json::Value>,
    field_definition: Option<String>,
    selected_record_index: Option<usize>,
    selection: Option<HostRecordSelection>,
) -> impl IntoView {
    let unit = summary.unit.clone().unwrap_or_default();
    let value = format_json_value(&summary.value, &unit);
    let reference_key = host_reference_key(&summary.key);
    let rows = source_rows(
        &records,
        &summary.key,
        reference_key,
        &unit,
        SourceValueKind::Stable,
        selected_record_index,
    );
    let groups = distinct_groups(
        &records,
        &summary.key,
        reference_key,
        &unit,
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
    let evidence_label = evidence.clone();
    let trigger = move || view! { <span>{value.clone()}</span> };
    let evidence_trigger = {
        let evidence = evidence.clone();
        move || view! { <span>{evidence.clone()}</span> }
    };

    view! {
        <article class="host-detail-card">
            <p class="host-detail-card__label">{card_label}</p>
            <div class="host-detail-card__value">
                <Hint label=hint_label trigger=trigger>
                    <SourceRowsCard
                        field_key=key
                        field_label=term_label
                        field_definition=field_definition
                        qualifiers=card_qualifiers
                        rows=rows
                        selected_record_index=selected_record_index
                        selection=selection
                    />
                </Hint>
            </div>
            <p class="host-detail-card__body">
                {if summary.disputed { "System counts disagree across records" } else { "Stable across source rows" }}
            </p>
            <QualifierBadges qualifiers=qualifiers />
            // A <div>, not <p>: the hint card holds block elements, and a <p>
            // would be auto-closed by the browser, breaking hydration.
            <div class="host-detail-card__meta">
                <Hint label=evidence_label trigger=evidence_trigger>
                    <DistinctValuesCard field_label=distinct_label groups=groups/>
                </Hint>
            </div>
        </article>
    }
}
