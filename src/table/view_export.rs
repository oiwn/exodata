use leptos::serde_json::{Map, Value};

pub const CSV_MIME_TYPE: &str = "text/csv; charset=utf-8";
pub const JSON_MIME_TYPE: &str = "application/json; charset=utf-8";

/// Serialize the currently displayed page rows and columns as CSV.
/// Shares the detail export conventions: raw source values, empty missing
/// cells, and RFC 4180 quoting for commas, quotes, CR, and LF.
pub fn export_csv(columns: &[String], rows: &[Value]) -> String {
    let mut output = String::new();
    output.push_str(
        &columns
            .iter()
            .map(|column| csv_escape(column))
            .collect::<Vec<_>>()
            .join(","),
    );
    output.push('\n');

    for row in rows {
        let values = columns
            .iter()
            .map(|column| {
                let value = row.get(column).unwrap_or(&Value::Null);
                csv_escape(&csv_value(value))
            })
            .collect::<Vec<_>>();
        output.push_str(&values.join(","));
        output.push('\n');
    }

    output
}

/// Serialize the currently displayed page rows and columns as a JSON array of
/// row objects, projected to the selected display columns in column order.
pub fn export_json(columns: &[String], rows: &[Value]) -> Result<String, String> {
    let projected = rows
        .iter()
        .map(|row| {
            let mut object = Map::new();
            for column in columns {
                object.insert(
                    column.clone(),
                    row.get(column).cloned().unwrap_or(Value::Null),
                );
            }
            Value::Object(object)
        })
        .collect::<Vec<_>>();

    leptos::serde_json::to_string_pretty(&projected)
        .map_err(|error| format!("Failed to serialize JSON export: {error}"))
}

fn csv_value(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::String(value) => value.clone(),
        Value::Array(_) | Value::Object(_) => value.to_string(),
    }
}

fn csv_escape(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use leptos::serde_json::json;

    #[test]
    fn csv_export_escapes_commas_quotes_and_newlines() {
        let rows = vec![json!({
            "name": "Kepler, \"Ten\"\nline",
            "mass": 3.15,
            "missing": null,
            "hidden": "not exported",
        })];
        let columns = vec![
            "name".to_string(),
            "mass".to_string(),
            "missing".to_string(),
        ];

        let csv = export_csv(&columns, &rows);

        assert_eq!(
            csv,
            "name,mass,missing\n\"Kepler, \"\"Ten\"\"\nline\",3.15,\n"
        );
    }

    #[test]
    fn json_export_projects_rows_to_selected_columns() {
        let rows = vec![
            json!({
                "pl_name": "Test b",
                "pl_rade": 1.5,
                "pl_eqt": null,
                "hidden": "not exported",
            }),
            json!({
                "pl_name": "Other c",
                "pl_rade": 2,
                "pl_eqt": 300,
                "hidden": "not exported",
            }),
        ];
        let columns = vec![
            "pl_name".to_string(),
            "pl_rade".to_string(),
            "pl_eqt".to_string(),
        ];

        let json = export_json(&columns, &rows).unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();
        let array = value.as_array().expect("top-level JSON array");
        assert_eq!(array.len(), 2);

        let first = array[0].as_object().expect("row object");
        assert_eq!(first.len(), 3);
        assert_eq!(first["pl_name"], "Test b");
        assert_eq!(first["pl_rade"], 1.5);
        assert!(first["pl_eqt"].is_null());
        assert!(!first.contains_key("hidden"));

        let second = array[1].as_object().expect("row object");
        assert_eq!(second["pl_name"], "Other c");
        assert_eq!(second["pl_rade"], 2);
        assert_eq!(second["pl_eqt"], 300);
    }

    #[test]
    fn export_handles_missing_keys_and_empty_rows() {
        let rows = vec![json!({"pl_name": "Test b"})];
        let columns = vec!["pl_name".to_string(), "pl_rade".to_string()];
        assert_eq!(export_csv(&columns, &rows), "pl_name,pl_rade\nTest b,\n");

        let json = export_json(&columns, &rows).unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();
        assert!(value[0]["pl_rade"].is_null());

        assert_eq!(export_csv(&columns, &[]), "pl_name,pl_rade\n");
        assert_eq!(export_json(&columns, &[]).unwrap(), "[]");
    }
}
