//! Shared on-demand source-details hint: a focusable trigger button plus a
//! non-modal dialog card that may contain nested hints.
//!
//! Progressive enhancement: the card content is always rendered in the DOM
//! and displayed in normal flow in the SSR markup. Only after hydration, an
//! effect sets `data-hint-ready="true"` on the root; CSS then hides the card
//! until it is opened, so users without JavaScript can still read every
//! source row directly on the page.
//!
//! Behavior: hover or focus opens the card, click/tap pins it, clicking an
//! unpinned card closes it when the click lands outside its root, and Escape
//! closes only the top-most open card (nested cards close innermost first).
//! The trigger is a `<button type="button">` with `aria-expanded` and
//! `aria-controls`; the card is a labelled non-modal `role="dialog"`.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU64, Ordering};

use exo_types::metadata::ColumnMetadata;
use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::serde_json::Value;
use leptos::web_sys::{FocusEvent, KeyboardEvent, MouseEvent, Node};
use wasm_bindgen::JsCast;

use crate::components::stellarhost_detail::format::{
    LimitKind, ReferenceDisplay, SelectionReason, format_json_value,
    format_number, format_value_with_errors, limit_kind, reference_display,
    reference_year, selection_reason,
};
use crate::i18n::*;
use crate::locale::localized_path;
use crate::server::functions::HostRecordSelection;

static NEXT_HINT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy)]
struct HintEntry {
    id: u64,
    root: NodeRef<Div>,
    open: RwSignal<bool>,
    pinned: RwSignal<bool>,
    hovered: RwSignal<bool>,
    focused: RwSignal<bool>,
}

thread_local! {
    static HINTS: RefCell<Vec<HintEntry>> = const { RefCell::new(Vec::new()) };
    static OPEN_ORDER: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    static GLOBAL_LISTENERS: Cell<bool> = const { Cell::new(false) };
}

fn hint_element_ids(id: u64) -> (String, String) {
    (format!("hint-trigger-{id}"), format!("hint-card-{id}"))
}

fn dismiss(
    open: RwSignal<bool>,
    pinned: RwSignal<bool>,
    hovered: RwSignal<bool>,
    focused: RwSignal<bool>,
) {
    pinned.set(false);
    hovered.set(false);
    focused.set(false);
    open.set(false);
}

fn close_hint(id: u64) {
    let entry = HINTS.with(|hints| {
        hints.borrow().iter().find(|entry| entry.id == id).copied()
    });
    if let Some(entry) = entry {
        dismiss(entry.open, entry.pinned, entry.hovered, entry.focused);
    }
}

fn install_global_listeners() {
    GLOBAL_LISTENERS.with(|installed| {
        if installed.replace(true) {
            return;
        }

        let _keydown =
            window_event_listener(ev::keydown, |event: KeyboardEvent| {
                if event.key() != "Escape" {
                    return;
                }
                let top = OPEN_ORDER.with(|order| order.borrow().last().copied());
                if let Some(id) = top {
                    event.prevent_default();
                    close_hint(id);
                }
            });

        let _click = window_event_listener(ev::click, |event: MouseEvent| {
            let target = event
                .target()
                .and_then(|target| target.dyn_into::<Node>().ok());
            let to_close = HINTS.with(|hints| {
                hints
                    .borrow()
                    .iter()
                    .copied()
                    .filter(|entry| {
                        if !entry.open.get_untracked()
                            || entry.pinned.get_untracked()
                        {
                            return false;
                        }
                        match (entry.root.get_untracked(), target.as_ref()) {
                            (Some(root), Some(target)) => {
                                !root.contains(Some(target))
                            }
                            _ => true,
                        }
                    })
                    .collect::<Vec<_>>()
            });
            for entry in to_close {
                dismiss(entry.open, entry.pinned, entry.hovered, entry.focused);
            }
        });
    });
}

#[component]
pub fn Hint(
    /// Human-readable name of the value or field this hint explains.
    #[prop(into)]
    label: String,
    /// Button content rendered inside the focusable trigger.
    #[prop(into)]
    trigger: ViewFn,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    let id = NEXT_HINT_ID.fetch_add(1, Ordering::Relaxed);
    let (trigger_id, card_id) = hint_element_ids(id);
    let card_id_for_trigger = card_id.clone();
    let trigger_label = label.clone();
    let card_label = label;
    let root = NodeRef::<Div>::new();
    let open = RwSignal::new(false);
    let pinned = RwSignal::new(false);
    let hovered = RwSignal::new(false);
    let focused = RwSignal::new(false);
    let ready = RwSignal::new(false);
    let entry = HintEntry {
        id,
        root,
        open,
        pinned,
        hovered,
        focused,
    };
    let class = if class.trim().is_empty() {
        "hint".to_string()
    } else {
        format!("hint {}", class.trim())
    };

    // Browser-only wiring. With `ssr` and `hydrate` both enabled (tests run
    // with `--all-features`), effects would run during server rendering; hints
    // inside async detail content render off the `LocalSet`, and the effect's
    // `spawn_local` panics and stalls the render.
    if cfg!(not(feature = "ssr")) {
        Effect::new(move |_| {
            install_global_listeners();
            HINTS.with(|hints| {
                let mut hints = hints.borrow_mut();
                if !hints.iter().any(|item| item.id == id) {
                    hints.push(entry);
                }
            });
            ready.set(true);
        });

        Effect::new(move |_| {
            let is_open = open.get();
            OPEN_ORDER.with(|order| {
                let mut order = order.borrow_mut();
                order.retain(|item| *item != id);
                if is_open {
                    order.push(id);
                }
            });
        });
    }

    on_cleanup(move || {
        HINTS.with(|hints| hints.borrow_mut().retain(|item| item.id != id));
        OPEN_ORDER.with(|order| order.borrow_mut().retain(|item| *item != id));
    });

    view! {
        <div
            class=class
            node_ref=root
            data-hint-ready=move || ready.get().then_some("true")
            data-open=move || open.get().then_some("true")
            on:mouseenter=move |_| {
                hovered.set(true);
                open.set(true);
            }
            on:mouseleave=move |_| {
                hovered.set(false);
                if !pinned.get_untracked() && !focused.get_untracked() {
                    open.set(false);
                }
            }
            on:focusin=move |_| {
                focused.set(true);
                open.set(true);
            }
            on:focusout=move |event: FocusEvent| {
                if pinned.get_untracked() {
                    return;
                }
                let still_inside = event
                    .related_target()
                    .and_then(|target| target.dyn_into::<Node>().ok())
                    .zip(root.get_untracked())
                    .is_some_and(|(node, root)| root.contains(Some(&node)));
                if !still_inside {
                    focused.set(false);
                    if !hovered.get_untracked() {
                        open.set(false);
                    }
                }
            }
        >
            <button
                type="button"
                class="hint__trigger"
                id=trigger_id
                aria-haspopup="dialog"
                aria-controls=card_id_for_trigger
                aria-expanded=move || open.get().to_string()
                aria-label=move || {
                    format!(
                        "{}: {}",
                        t_string!(i18n, hint.show_details),
                        trigger_label.clone()
                    )
                }
                on:click=move |_| {
                    if pinned.get_untracked() {
                        dismiss(open, pinned, hovered, focused);
                    } else {
                        pinned.set(true);
                        open.set(true);
                    }
                }
            >
                {trigger.run()}
                <span class="hint__marker" aria-hidden="true">"ⓘ"</span>
            </button>
            <div
                class="hint__card"
                id=card_id
                role="dialog"
                aria-modal="false"
                aria-label=move || {
                    format!(
                        "{}: {}",
                        t_string!(i18n, hint.details_label),
                        card_label.clone()
                    )
                }
            >
                {children()}
            </div>
        </div>
    }
}

/// How a summary card value is rendered for each source row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceValueKind {
    Numeric,
    Stable,
    Categorical,
}

/// One source row as shown in the on-demand value card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceRowData {
    pub index: usize,
    pub value: String,
    pub limit_flag: Option<i64>,
    pub reference: ReferenceDisplay,
    pub year: Option<String>,
    pub is_selected: bool,
}

/// One distinct value with its row count and distinct source references.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DistinctGroupData {
    pub value: String,
    pub count: usize,
    pub sources: Vec<String>,
}

/// Distinguishes true mass from minimum-mass (`M sin i`) provenance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MassProvenance {
    TrueMass,
    MinimumMass,
    Unknown,
}

/// Terms explained by nested hints inside a value card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QualifierKind {
    UpperLimit,
    LowerLimit,
    LimitFlag(i64),
    MinimumMass,
    TrueMass,
}

pub fn metadata_definition(
    metadata: &HashMap<String, ColumnMetadata>,
    key: &str,
) -> Option<String> {
    metadata
        .get(key)
        .and_then(|item| item.description.as_deref())
        .map(str::trim)
        .filter(|description| !description.is_empty())
        .map(ToString::to_string)
}

pub fn glossary_anchor_for_key(key: &str) -> Option<&'static str> {
    match key {
        "st_teff" => Some("effective-temperature"),
        "st_spectype" => Some("spectral-type"),
        "pl_eqt" => Some("equilibrium-temperature"),
        "pl_orbper" => Some("orbital-period"),
        "pl_orbsmax" => Some("au"),
        "pl_rade" => Some("earth-radius"),
        "hostname" => Some("host-star"),
        _ => None,
    }
}

pub fn selected_limit(record: &Value, key: &str) -> Option<LimitKind> {
    let flag = record.get(format!("{key}lim")).and_then(Value::as_i64);
    limit_kind(flag)
}

pub fn mass_provenance(key: &str, record: &Value) -> Option<MassProvenance> {
    if key == "pl_masse" {
        return Some(MassProvenance::TrueMass);
    }
    if key != "pl_bmasse" {
        return None;
    }
    let raw = record
        .get("pl_bmassprov")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    match raw.to_ascii_lowercase().as_str() {
        "mass" | "msin(i)/sin(i)" => Some(MassProvenance::TrueMass),
        "msini" => Some(MassProvenance::MinimumMass),
        _ => Some(MassProvenance::Unknown),
    }
}

pub fn value_qualifiers(
    key: &str,
    selected_record: Option<&Value>,
) -> Vec<QualifierKind> {
    let Some(record) = selected_record else {
        return Vec::new();
    };
    let mut qualifiers = Vec::new();
    match mass_provenance(key, record) {
        Some(MassProvenance::TrueMass) => {
            qualifiers.push(QualifierKind::TrueMass);
        }
        Some(MassProvenance::MinimumMass) => {
            qualifiers.push(QualifierKind::MinimumMass);
        }
        Some(MassProvenance::Unknown) | None => {}
    }
    if let Some(kind) = selected_limit(record, key) {
        qualifiers.push(match kind {
            LimitKind::Upper => QualifierKind::UpperLimit,
            LimitKind::Lower => QualifierKind::LowerLimit,
            LimitKind::Other(flag) => QualifierKind::LimitFlag(flag),
        });
    }
    qualifiers
}

pub fn source_rows(
    records: &[Value],
    key: &str,
    reference_key: &str,
    unit: &str,
    kind: SourceValueKind,
    selected_record_index: Option<usize>,
) -> Vec<SourceRowData> {
    let err1_key = format!("{key}err1");
    let err2_key = format!("{key}err2");
    let lim_key = format!("{key}lim");
    records
        .iter()
        .enumerate()
        .map(|(index, record)| {
            let value = match kind {
                SourceValueKind::Numeric => format_value_with_errors(
                    record.get(key).and_then(Value::as_f64),
                    record.get(&err1_key).and_then(Value::as_f64),
                    record.get(&err2_key).and_then(Value::as_f64),
                    unit,
                ),
                SourceValueKind::Stable => format_json_value(
                    record.get(key).unwrap_or(&Value::Null),
                    unit,
                ),
                SourceValueKind::Categorical => record
                    .get(key)
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
                    .unwrap_or("—")
                    .to_string(),
            };
            SourceRowData {
                index,
                value,
                limit_flag: record.get(&lim_key).and_then(Value::as_i64),
                reference: reference_display(record, reference_key),
                year: reference_year(record, reference_key),
                is_selected: selected_record_index == Some(index),
            }
        })
        .collect()
}

fn source_label(record: &Value, reference_key: &str) -> Option<String> {
    match reference_display(record, reference_key) {
        ReferenceDisplay::Link { label, .. } | ReferenceDisplay::Text(label) => {
            Some(label)
        }
        ReferenceDisplay::Missing => None,
    }
}

pub fn distinct_groups(
    records: &[Value],
    key: &str,
    reference_key: &str,
    unit: &str,
    kind: SourceValueKind,
) -> Vec<DistinctGroupData> {
    let mut grouped: BTreeMap<String, (usize, Vec<String>)> = BTreeMap::new();

    for record in records {
        let display = match kind {
            SourceValueKind::Numeric => {
                let Some(value) = record
                    .get(key)
                    .and_then(Value::as_f64)
                    .filter(|value| value.is_finite())
                else {
                    continue;
                };
                let formatted = format_number(value);
                if unit.is_empty() {
                    formatted
                } else {
                    format!("{formatted} {unit}")
                }
            }
            SourceValueKind::Stable => {
                let value = record.get(key).unwrap_or(&Value::Null);
                if value.is_null() {
                    continue;
                }
                if value.as_str().is_some_and(|text| text.trim().is_empty()) {
                    continue;
                }
                format_json_value(value, unit)
            }
            SourceValueKind::Categorical => {
                let Some(value) = record
                    .get(key)
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
                else {
                    continue;
                };
                value.to_string()
            }
        };
        let entry = grouped.entry(display).or_default();
        entry.0 += 1;
        if let Some(source) = source_label(record, reference_key)
            && !entry.1.contains(&source)
        {
            entry.1.push(source);
        }
    }

    let mut groups = grouped
        .into_iter()
        .map(|(value, (count, sources))| DistinctGroupData {
            value,
            count,
            sources,
        })
        .collect::<Vec<_>>();
    groups.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.value.cmp(&right.value))
    });
    groups
}

#[component]
pub fn TermHint(
    /// Human-readable term.
    #[prop(into)]
    term: String,
    /// Definition from column metadata or a short locale text.
    #[prop(into)]
    definition: String,
    href: Option<String>,
) -> impl IntoView {
    let i18n = use_i18n();
    let trigger_term = term.clone();
    let trigger = move || view! { <span>{trigger_term.clone()}</span> };
    let card_term = term.clone();
    view! {
        <Hint label=term trigger=trigger class="hint hint--term">
            <div class="hint-card hint-card--term">
                <p class="hint-card__term">{card_term}</p>
                <p class="hint-card__definition">{definition}</p>
                {href.map(|href| view! {
                    <a
                        class="hint-card__term-link"
                        href=href
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        {t_string!(i18n, hint.glossary_link)}
                    </a>
                })}
            </div>
        </Hint>
    }
}

#[component]
pub fn NestedTerms(
    field_key: String,
    field_label: String,
    field_definition: Option<String>,
    qualifiers: Vec<QualifierKind>,
) -> impl IntoView {
    let i18n = use_i18n();
    let definition = field_definition
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| match field_key.as_str() {
            "st_teff" => {
                t_string!(i18n, hint.term_effective_temperature).to_string()
            }
            "st_mass" => t_string!(i18n, hint.term_stellar_mass).to_string(),
            "st_rad" => t_string!(i18n, hint.term_stellar_radius).to_string(),
            "st_age" => t_string!(i18n, hint.term_stellar_age).to_string(),
            "st_lum" => t_string!(i18n, hint.term_luminosity).to_string(),
            "st_met" => t_string!(i18n, hint.term_metallicity).to_string(),
            "st_logg" => t_string!(i18n, hint.term_surface_gravity).to_string(),
            "st_spectype" => t_string!(i18n, hint.term_spectral_type).to_string(),
            "sy_dist" => t_string!(i18n, hint.term_distance).to_string(),
            "sy_plx" => t_string!(i18n, hint.term_parallax).to_string(),
            "sy_pnum" => t_string!(i18n, hint.term_planet_count).to_string(),
            "sy_snum" => t_string!(i18n, hint.term_star_count).to_string(),
            "sy_mnum" => t_string!(i18n, hint.term_moon_count).to_string(),
            "hostname" => t_string!(i18n, hint.term_host_name).to_string(),
            "discoverymethod" => {
                t_string!(i18n, hint.term_discovery_method).to_string()
            }
            "disc_year" => t_string!(i18n, hint.term_discovery_year).to_string(),
            "pl_orbper" => t_string!(i18n, hint.term_orbital_period).to_string(),
            "pl_orbsmax" => {
                t_string!(i18n, hint.term_semi_major_axis).to_string()
            }
            "pl_rade" => t_string!(i18n, hint.term_planet_radius).to_string(),
            "pl_bmasse" | "pl_masse" => {
                t_string!(i18n, hint.term_planet_mass).to_string()
            }
            "pl_dens" => t_string!(i18n, hint.term_planet_density).to_string(),
            "pl_eqt" => {
                t_string!(i18n, hint.term_equilibrium_temperature).to_string()
            }
            _ => t_string!(i18n, hint.term_generic).to_string(),
        });
    let href = glossary_anchor_for_key(&field_key).map(|anchor| {
        format!(
            "{}#{}",
            localized_path("/learn/glossary", i18n.get_locale_untracked()),
            anchor
        )
    });
    let qualifier_terms = qualifiers
        .into_iter()
        .map(|kind| {
            let (term, definition) = match kind {
                QualifierKind::UpperLimit => (
                    t_string!(i18n, hint.upper_limit).to_string(),
                    t_string!(i18n, hint.term_upper_limit).to_string(),
                ),
                QualifierKind::LowerLimit => (
                    t_string!(i18n, hint.lower_limit).to_string(),
                    t_string!(i18n, hint.term_lower_limit).to_string(),
                ),
                QualifierKind::LimitFlag(flag) => (
                    format!("{} {flag}", t_string!(i18n, hint.limit_flag_prefix)),
                    t_string!(i18n, hint.term_limit_flag).to_string(),
                ),
                QualifierKind::MinimumMass => (
                    t_string!(i18n, hint.mass_minimum).to_string(),
                    t_string!(i18n, hint.term_minimum_mass).to_string(),
                ),
                QualifierKind::TrueMass => (
                    t_string!(i18n, hint.mass_true).to_string(),
                    t_string!(i18n, hint.term_true_mass).to_string(),
                ),
            };
            view! { <TermHint term=term definition=definition href=None/> }
        })
        .collect::<Vec<_>>();

    view! {
        <div class="hint-card__terms">
            <TermHint
                term=field_label.clone()
                definition=definition
                href=href
            />
            {qualifier_terms}
        </div>
    }
}

#[component]
pub fn QualifierBadges(qualifiers: Vec<QualifierKind>) -> impl IntoView {
    let i18n = use_i18n();
    let badges = qualifiers
        .into_iter()
        .map(|kind| {
            let label = match kind {
                QualifierKind::UpperLimit => {
                    t_string!(i18n, hint.upper_limit).to_string()
                }
                QualifierKind::LowerLimit => {
                    t_string!(i18n, hint.lower_limit).to_string()
                }
                QualifierKind::LimitFlag(flag) => {
                    format!("{} {flag}", t_string!(i18n, hint.limit_flag_prefix))
                }
                QualifierKind::MinimumMass => {
                    t_string!(i18n, hint.mass_minimum).to_string()
                }
                QualifierKind::TrueMass => {
                    t_string!(i18n, hint.mass_true).to_string()
                }
            };
            view! { <span class="hint-qualifier">{label}</span> }
        })
        .collect::<Vec<_>>();

    view! {
        <p class="hint-qualifiers">
            {(!badges.is_empty()).then_some(badges)}
        </p>
    }
}

#[component]
pub fn DistinctValuesCard(
    field_label: String,
    groups: Vec<DistinctGroupData>,
) -> impl IntoView {
    let i18n = use_i18n();
    let items = groups
        .into_iter()
        .map(|group| {
            let sources = if group.sources.is_empty() {
                t_string!(i18n, hint.no_sources).to_string()
            } else {
                group.sources.join(", ")
            };
            view! {
                <li class="hint-card__distinct-item">
                    <span class="hint-card__distinct-value">{group.value}</span>
                    <span class="hint-card__distinct-count">
                        {t!(
                            i18n,
                            hint.source_count,
                            count = group.count.to_string()
                        )}
                    </span>
                    <span class="hint-card__distinct-sources">{sources}</span>
                </li>
            }
        })
        .collect::<Vec<_>>();

    view! {
        <div class="hint-card">
            <p class="hint-card__title">
                {t!(i18n, hint.distinct_title, field = field_label)}
            </p>
            <ul class="hint-card__distinct">{items}</ul>
        </div>
    }
}

#[component]
pub fn SourceRowsCard(
    field_key: String,
    field_label: String,
    field_definition: Option<String>,
    qualifiers: Vec<QualifierKind>,
    rows: Vec<SourceRowData>,
    selected_record_index: Option<usize>,
    selection: Option<HostRecordSelection>,
    #[prop(optional)] unique_default: bool,
) -> impl IntoView {
    let i18n = use_i18n();
    let record_count = rows.len();
    let selected_row_text = match selected_record_index {
        Some(index) => {
            t!(i18n, hint.selected_row, row = (index + 1).to_string()).into_any()
        }
        None => t_string!(i18n, hint.selection_unavailable).into_any(),
    };
    let reason_text = if unique_default {
        t_string!(i18n, hint.selection_default).into_any()
    } else {
        let reason = selection_reason(selection.as_ref(), record_count);
        match reason {
            SelectionReason::SingleRow => {
                t_string!(i18n, hint.selection_single).into_any()
            }
            SelectionReason::MostComplete { populated, total } => t!(
                i18n,
                hint.selection_best,
                populated = populated.to_string(),
                total = total.to_string()
            )
            .into_any(),
            SelectionReason::TieBreak { populated, total } => t!(
                i18n,
                hint.selection_tie,
                populated = populated.to_string(),
                total = total.to_string()
            )
            .into_any(),
            SelectionReason::Unavailable => {
                t_string!(i18n, hint.selection_unavailable).into_any()
            }
        }
    };
    let row_views = rows
        .into_iter()
        .map(|row| {
            let limit_text = limit_kind(row.limit_flag).map(|kind| match kind {
                LimitKind::Upper => t_string!(i18n, hint.upper_limit).to_string(),
                LimitKind::Lower => t_string!(i18n, hint.lower_limit).to_string(),
                LimitKind::Other(flag) => {
                    format!("{} {flag}", t_string!(i18n, hint.limit_flag_prefix))
                }
            });
            let reference_view = match row.reference {
                ReferenceDisplay::Link { href, label } => view! {
                    <a
                        class="hint-card__ref-link"
                        href=href
                        target="_blank"
                        rel="nofollow noopener noreferrer"
                    >
                        {label}
                    </a>
                }
                .into_any(),
                ReferenceDisplay::Text(label) => {
                    view! { <span>{label}</span> }.into_any()
                }
                ReferenceDisplay::Missing => view! {
                    <span>{t_string!(i18n, hint.not_available)}</span>
                }
                .into_any(),
            };
            let year = row.year.unwrap_or_else(|| {
                t_string!(i18n, hint.not_available).to_string()
            });
            let row_class = if row.is_selected {
                "hint-card__row hint-card__row--selected"
            } else {
                "hint-card__row"
            };

            view! {
                <li class=row_class>
                    <div class="hint-card__row-head">
                        <span class="hint-card__row-index">
                            {t!(
                                i18n,
                                hint.row,
                                row = (row.index + 1).to_string()
                            )}
                        </span>
                        <span class="hint-card__value">{row.value}</span>
                        {row.is_selected
                            .then(|| {
                                view! {
                                    <span class="hint-card__badge">
                                        {t_string!(i18n, hint.selected)}
                                    </span>
                                }
                            })}
                    </div>
                    <div class="hint-card__row-meta">
                        {limit_text
                            .map(|limit| {
                                view! {
                                    <span class="hint-card__limit">
                                        {t_string!(i18n, hint.limit)}": " {limit}
                                    </span>
                                }
                            })}
                        <span class="hint-card__reference">
                            {t_string!(i18n, hint.reference)}": " {reference_view}
                        </span>
                        <span class="hint-card__year">
                            {t_string!(i18n, hint.year)}": " {year}
                        </span>
                    </div>
                </li>
            }
        })
        .collect::<Vec<_>>();

    view! {
        <div class="hint-card">
            <p class="hint-card__title">
                {t!(i18n, hint.source_rows_title, field = field_label.clone())}
            </p>
            <p class="hint-card__selection">{selected_row_text}</p>
            <p class="hint-card__reason">{reason_text}</p>
            <NestedTerms
                field_key=field_key
                field_label=field_label
                field_definition=field_definition
                qualifiers=qualifiers
            />
            <ol class="hint-card__rows">{row_views}</ol>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::learn::GLOSSARY;
    use leptos::serde_json::json;

    #[test]
    fn hint_ids_pair_trigger_and_card() {
        let (trigger, card) = hint_element_ids(7);
        assert_eq!(trigger, "hint-trigger-7");
        assert_eq!(card, "hint-card-7");
    }

    #[test]
    fn glossary_anchors_exist_in_shared_glossary() {
        for key in [
            "st_teff",
            "st_spectype",
            "pl_eqt",
            "pl_orbper",
            "pl_orbsmax",
            "pl_rade",
            "hostname",
        ] {
            let anchor = glossary_anchor_for_key(key).unwrap();
            assert!(
                GLOSSARY.iter().any(|term| term.id == anchor),
                "missing glossary anchor {anchor} for {key}"
            );
        }
        assert_eq!(glossary_anchor_for_key("st_mass"), None);
    }

    #[test]
    fn distinct_groups_count_values_and_collect_sources() {
        let records = vec![
            json!({"pl_rade": 2.5, "pl_refname": "Ref A"}),
            json!({"pl_rade": 2.7, "pl_refname": "Ref B"}),
            json!({"pl_rade": 2.5, "pl_refname": "Ref A"}),
            json!({"pl_rade": null, "pl_refname": "Ref C"}),
        ];
        let groups = distinct_groups(
            &records,
            "pl_rade",
            "pl_refname",
            "Rearth",
            SourceValueKind::Numeric,
        );
        assert_eq!(
            groups,
            vec![
                DistinctGroupData {
                    value: "2.50 Rearth".to_string(),
                    count: 2,
                    sources: vec!["Ref A".to_string()],
                },
                DistinctGroupData {
                    value: "2.70 Rearth".to_string(),
                    count: 1,
                    sources: vec!["Ref B".to_string()],
                },
            ]
        );

        let categorical = vec![
            json!({"discoverymethod": "Transit", "pl_refname": "Ref A"}),
            json!({"discoverymethod": "Transit", "pl_refname": "Ref B"}),
            json!({"discoverymethod": "Imaging", "pl_refname": "Ref B"}),
        ];
        let groups = distinct_groups(
            &categorical,
            "discoverymethod",
            "pl_refname",
            "",
            SourceValueKind::Categorical,
        );
        assert_eq!(groups[0].value, "Transit");
        assert_eq!(groups[0].count, 2);
        assert_eq!(
            groups[0].sources,
            vec!["Ref A".to_string(), "Ref B".to_string()]
        );
    }

    #[test]
    fn metadata_definitions_trim_and_ignore_blank_descriptions() {
        let metadata = HashMap::from([
            (
                "pl_eqt".to_string(),
                ColumnMetadata {
                    name: "pl_eqt".to_string(),
                    description: Some(
                        " Equilibrium Temperature [K] ".to_string(),
                    ),
                    unit: Some("K".to_string()),
                    datatype: "Double".to_string(),
                },
            ),
            (
                "pl_dens".to_string(),
                ColumnMetadata {
                    name: "pl_dens".to_string(),
                    description: Some("   ".to_string()),
                    unit: None,
                    datatype: "Double".to_string(),
                },
            ),
        ]);
        assert_eq!(
            metadata_definition(&metadata, "pl_eqt").as_deref(),
            Some("Equilibrium Temperature [K]")
        );
        assert_eq!(metadata_definition(&metadata, "pl_dens"), None);
        assert_eq!(metadata_definition(&metadata, "missing"), None);
    }

    #[test]
    fn mass_provenance_separates_true_and_minimum_mass_qualifiers() {
        let minimum =
            json!({"pl_bmasse": 2.0, "pl_bmassprov": "Msini", "pl_bmasselim": 1});
        assert_eq!(
            mass_provenance("pl_bmasse", &minimum),
            Some(MassProvenance::MinimumMass)
        );
        assert_eq!(
            value_qualifiers("pl_bmasse", Some(&minimum)),
            vec![QualifierKind::MinimumMass, QualifierKind::UpperLimit]
        );

        let true_mass =
            json!({"pl_bmasse": 2.0, "pl_bmassprov": "Mass", "pl_bmasselim": -1});
        assert_eq!(
            mass_provenance("pl_bmasse", &true_mass),
            Some(MassProvenance::TrueMass)
        );
        assert_eq!(
            value_qualifiers("pl_bmasse", Some(&true_mass)),
            vec![QualifierKind::TrueMass, QualifierKind::LowerLimit]
        );

        let corrected =
            json!({"pl_bmasse": 2.0, "pl_bmassprov": "Msin(i)/sin(i)"});
        assert_eq!(
            mass_provenance("pl_bmasse", &corrected),
            Some(MassProvenance::TrueMass)
        );
        assert_eq!(
            mass_provenance("pl_masse", &json!({})),
            Some(MassProvenance::TrueMass)
        );
        assert_eq!(
            value_qualifiers("pl_rade", Some(&json!({"pl_radelim": 2}))),
            vec![QualifierKind::LimitFlag(2)]
        );
        assert!(value_qualifiers("pl_rade", None).is_empty());
    }

    #[test]
    fn source_rows_include_missing_and_selected_markers() {
        let records = vec![
            json!({"st_mass": 1.0, "st_masserr1": 0.1, "st_masserr2": -0.1, "st_refname": "Ref A"}),
            json!({"st_mass": null, "st_refname": "Ref B"}),
        ];
        let rows = source_rows(
            &records,
            "st_mass",
            "st_refname",
            "Msun",
            SourceValueKind::Numeric,
            Some(1),
        );
        assert_eq!(rows[0].value, "1 ± 0.10 Msun");
        assert!(!rows[0].is_selected);
        assert_eq!(rows[1].value, "—");
        assert!(rows[1].is_selected);
    }
}
