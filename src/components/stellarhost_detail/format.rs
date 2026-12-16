use leptos::serde_json::Value;

use crate::server::functions::{
    HostRecordSelection, NumericFieldSummary, StableValueSummary,
};

pub fn alias_label(key: &str) -> &'static str {
    match key {
        "hd_name" => "HD",
        "hip_name" => "HIP",
        "tic_id" => "TIC",
        _ => "Alias",
    }
}

pub fn column_label(key: &str) -> String {
    match key {
        "st_refname" => "Stellar Ref".to_string(),
        "sy_refname" => "System Ref".to_string(),
        _ => key.replace('_', " ").to_uppercase(),
    }
}

pub fn host_reference_key(key: &str) -> &'static str {
    if key.starts_with("sy_") {
        "sy_refname"
    } else {
        "st_refname"
    }
}

pub fn format_numeric_primary(summary: &NumericFieldSummary) -> String {
    let number = format_number(summary.value);
    match summary.unit.as_deref() {
        Some(unit) if !unit.is_empty() => format!("{number} {unit}"),
        _ => number,
    }
}

pub fn format_json_value(value: &Value, unit: &str) -> String {
    match value {
        Value::Null => "—".to_string(),
        Value::String(text) => text.clone(),
        Value::Number(number) => {
            let formatted = if let Some(value) = number.as_f64() {
                format_number(value)
            } else if let Some(value) = number.as_i64() {
                value.to_string()
            } else if let Some(value) = number.as_u64() {
                value.to_string()
            } else {
                number.to_string()
            };

            if unit.is_empty() {
                formatted
            } else {
                format!("{formatted} {unit}")
            }
        }
        Value::Bool(value) => {
            if *value {
                "Yes".to_string()
            } else {
                "No".to_string()
            }
        }
        _ => value.to_string(),
    }
}

pub fn format_stable_value(summary: &StableValueSummary) -> String {
    format_json_value(&summary.value, summary.unit.as_deref().unwrap_or(""))
}

pub fn format_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else if value.abs() < 0.01 || value.abs() >= 10000.0 {
        format!("{value:.2e}")
    } else if value.abs() >= 100.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitKind {
    Upper,
    Lower,
    Other(i64),
}

pub fn limit_kind(flag: Option<i64>) -> Option<LimitKind> {
    match flag {
        None | Some(0) => None,
        Some(1) => Some(LimitKind::Upper),
        Some(-1) => Some(LimitKind::Lower),
        Some(other) => Some(LimitKind::Other(other)),
    }
}

pub fn format_value_with_errors(
    value: Option<f64>,
    err1: Option<f64>,
    err2: Option<f64>,
    unit: &str,
) -> String {
    let Some(value) = value.filter(|value| value.is_finite()) else {
        return "—".to_string();
    };
    let err1 = err1.filter(|value| value.is_finite()).map(f64::abs);
    let err2 = err2.filter(|value| value.is_finite()).map(f64::abs);
    let text = match (err1, err2) {
        (Some(upper), Some(lower)) => {
            let upper_text = format_number(upper);
            let lower_text = format_number(lower);
            if (upper - lower).abs() <= 1e-9 * upper.max(lower).max(1.0) {
                format!("{} ± {upper_text}", format_number(value))
            } else {
                format!("{} +{upper_text} / -{lower_text}", format_number(value))
            }
        }
        (Some(error), None) | (None, Some(error)) => {
            format!("{} ± {}", format_number(value), format_number(error))
        }
        (None, None) => format_number(value),
    };

    if unit.is_empty() {
        text
    } else {
        format!("{text} {unit}")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionReason {
    SingleRow,
    MostComplete { populated: usize, total: usize },
    TieBreak { populated: usize, total: usize },
    Unavailable,
}

pub fn selection_reason(
    selection: Option<&HostRecordSelection>,
    record_count: usize,
) -> SelectionReason {
    let Some(selection) = selection else {
        return SelectionReason::Unavailable;
    };
    if selection.populated_fields == 0 {
        return SelectionReason::Unavailable;
    }
    if record_count <= 1 {
        return SelectionReason::SingleRow;
    }
    if selection.tied_best_rows > 1 {
        SelectionReason::TieBreak {
            populated: selection.populated_fields,
            total: selection.total_fields,
        }
    } else {
        SelectionReason::MostComplete {
            populated: selection.populated_fields,
            total: selection.total_fields,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReferenceDisplay {
    Missing,
    Text(String),
    Link { href: String, label: String },
}

pub fn reference_display(record: &Value, key: &str) -> ReferenceDisplay {
    let raw = record
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    if raw.is_empty() {
        return ReferenceDisplay::Missing;
    }
    match crate::table::parse_reference_link(raw) {
        Some(link) => ReferenceDisplay::Link {
            href: link.href,
            label: link.label,
        },
        None => ReferenceDisplay::Text(raw.to_string()),
    }
}

pub fn reference_year(record: &Value, key: &str) -> Option<String> {
    for field in ["st_year", "year", "ref_year"] {
        match record.get(field) {
            Some(Value::Number(number)) => {
                if let Some(year) = number.as_i64()
                    && (1800..=2100).contains(&year)
                {
                    return Some(year.to_string());
                }
            }
            Some(Value::String(text)) => {
                if let Some(year) = extract_year(text) {
                    return Some(year);
                }
            }
            _ => {}
        }
    }
    let reference = reference_display(record, key);
    let label = match &reference {
        ReferenceDisplay::Link { label, .. } | ReferenceDisplay::Text(label) => {
            label
        }
        ReferenceDisplay::Missing => return None,
    };
    extract_year(label).or_else(|| match reference {
        ReferenceDisplay::Link { href, .. } => extract_bibcode_year(&href),
        _ => None,
    })
}

fn extract_bibcode_year(href: &str) -> Option<String> {
    let bytes = href.as_bytes();
    if bytes.len() < 6 {
        return None;
    }
    for index in 0..=bytes.len() - 6 {
        if !bytes[index..index + 4]
            .iter()
            .all(|byte| byte.is_ascii_digit())
        {
            continue;
        }
        if bytes[index + 4..index + 6]
            .iter()
            .any(|byte| !byte.is_ascii_uppercase())
        {
            continue;
        }
        if index > 0 && bytes[index - 1].is_ascii_alphanumeric() {
            continue;
        }
        let year = href[index..index + 4].parse::<u16>().ok()?;
        if (1800..=2100).contains(&year) {
            return Some(year.to_string());
        }
    }
    None
}

fn extract_year(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    if bytes.len() < 4 {
        return None;
    }
    for index in 0..=bytes.len() - 4 {
        if !bytes[index..index + 4]
            .iter()
            .all(|byte| byte.is_ascii_digit())
        {
            continue;
        }
        if index > 0 && bytes[index - 1].is_ascii_digit() {
            continue;
        }
        if index + 4 < bytes.len() && bytes[index + 4].is_ascii_digit() {
            continue;
        }
        let year = text[index..index + 4].parse::<u16>().ok()?;
        if (1800..=2100).contains(&year) {
            return Some(year.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use leptos::serde_json::json;

    #[test]
    fn formats_value_with_symmetric_and_asymmetric_errors() {
        assert_eq!(
            format_value_with_errors(Some(4509.0), Some(64.0), Some(-64.0), "K"),
            "4509 ± 64 K"
        );
        assert_eq!(
            format_value_with_errors(Some(4509.0), Some(70.0), Some(-60.0), "K"),
            "4509 +70 / -60 K"
        );
        assert_eq!(
            format_value_with_errors(Some(4509.0), None, None, "K"),
            "4509 K"
        );
        assert_eq!(
            format_value_with_errors(None, Some(64.0), Some(-64.0), "K"),
            "—"
        );
    }

    #[test]
    fn maps_limit_flags_to_explicit_kinds() {
        assert_eq!(limit_kind(None), None);
        assert_eq!(limit_kind(Some(0)), None);
        assert_eq!(limit_kind(Some(1)), Some(LimitKind::Upper));
        assert_eq!(limit_kind(Some(-1)), Some(LimitKind::Lower));
        assert_eq!(limit_kind(Some(2)), Some(LimitKind::Other(2)));
    }

    #[test]
    fn selection_reason_covers_single_best_tied_and_missing() {
        let selection = HostRecordSelection {
            populated_fields: 8,
            total_fields: 10,
            tied_best_rows: 1,
        };
        assert_eq!(
            selection_reason(Some(&selection), 2),
            SelectionReason::MostComplete {
                populated: 8,
                total: 10
            }
        );
        assert_eq!(
            selection_reason(Some(&selection), 1),
            SelectionReason::SingleRow
        );
        let tied = HostRecordSelection {
            tied_best_rows: 2,
            ..selection.clone()
        };
        assert_eq!(
            selection_reason(Some(&tied), 3),
            SelectionReason::TieBreak {
                populated: 8,
                total: 10
            }
        );
        assert_eq!(selection_reason(None, 2), SelectionReason::Unavailable);
        let empty = HostRecordSelection {
            populated_fields: 0,
            ..selection
        };
        assert_eq!(
            selection_reason(Some(&empty), 2),
            SelectionReason::Unavailable
        );
    }

    #[test]
    fn reference_links_accept_only_safe_http_anchors() {
        let safe = json!({
            "st_refname": r#"<a refstr=STASSUN_ET_AL__2019 href=https://ui.adsabs.harvard.edu/abs/2019AJ....158..138S/abstract target=ref>TICv8</a>"#
        });
        assert_eq!(
            reference_display(&safe, "st_refname"),
            ReferenceDisplay::Link {
                href: "https://ui.adsabs.harvard.edu/abs/2019AJ....158..138S/abstract"
                    .to_string(),
                label: "TICv8".to_string(),
            }
        );

        let unsafe_link = json!({
            "st_refname": r#"<a href="javascript:alert(1)">Bad</a>"#
        });
        assert!(matches!(
            reference_display(&unsafe_link, "st_refname"),
            ReferenceDisplay::Text(_)
        ));

        let missing = json!({"st_refname": null});
        assert_eq!(
            reference_display(&missing, "st_refname"),
            ReferenceDisplay::Missing
        );
    }

    #[test]
    fn reference_year_reads_fields_or_year_in_reference_text() {
        let explicit = json!({"st_refname": "TICv8", "st_year": 2019});
        assert_eq!(
            reference_year(&explicit, "st_refname"),
            Some("2019".to_string())
        );

        let in_label = json!({"st_refname": "Brewer et al. 2016"});
        assert_eq!(
            reference_year(&in_label, "st_refname"),
            Some("2016".to_string())
        );

        let absent = json!({"st_refname": "Q1-Q8 KOI Table"});
        assert_eq!(reference_year(&absent, "st_refname"), None);

        let bibcode = json!({
            "st_refname": r#"<a href=https://ui.adsabs.harvard.edu/abs/2019AJ....158..138S/abstract>TICv8</a>"#
        });
        assert_eq!(
            reference_year(&bibcode, "st_refname"),
            Some("2019".to_string())
        );
    }
}
