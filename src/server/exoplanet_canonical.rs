use exo_core::highlights::HighlightIndex;
use exo_types::metadata::ColumnMetadata;
use serde_json::Value;
use std::collections::HashMap;

use super::data::transform::{
    into_categorical_field_summary, into_numeric_field_summary,
    into_stable_value_summary,
};
use super::functions::ExoplanetCanonicalSummary;
use super::stellarhost_canonical::{
    summarize_categorical_field, summarize_numeric_field, summarize_stable_field,
};

const MASS_FALLBACK_KEY: &str = "pl_masse";

pub fn build_canonical_exoplanet(
    records: &[Value],
    metadata: &HashMap<String, ColumnMetadata>,
) -> ExoplanetCanonicalSummary {
    let selected = exo_core::selection::exoplanet_record_index(records)
        .map(|index| &records[index]);
    let mut canonical = ExoplanetCanonicalSummary {
        hostname: summarize_stable_field(records, "hostname", metadata, selected)
            .map(into_stable_value_summary),
        discovery_method: summarize_categorical_field(
            records,
            "discoverymethod",
            metadata,
            selected,
        )
        .map(into_categorical_field_summary),
        discovery_year: summarize_stable_field(
            records,
            "disc_year",
            metadata,
            selected,
        )
        .map(into_stable_value_summary),
        orbital_period: summarize_numeric_field(
            records,
            "pl_orbper",
            metadata,
            selected,
        )
        .map(into_numeric_field_summary),
        semi_major_axis: summarize_numeric_field(
            records,
            "pl_orbsmax",
            metadata,
            selected,
        )
        .map(into_numeric_field_summary),
        radius: summarize_numeric_field(records, "pl_rade", metadata, selected)
            .map(into_numeric_field_summary),
        mass: summarize_numeric_field(records, "pl_bmasse", metadata, selected)
            .map(into_numeric_field_summary),
        density: summarize_numeric_field(records, "pl_dens", metadata, selected)
            .map(into_numeric_field_summary),
        equilibrium_temperature: summarize_numeric_field(
            records, "pl_eqt", metadata, selected,
        )
        .map(into_numeric_field_summary),
        highlights: Vec::new(),
    };

    if canonical.mass.is_none() {
        canonical.mass = summarize_numeric_field(
            records,
            MASS_FALLBACK_KEY,
            metadata,
            selected,
        )
        .map(into_numeric_field_summary);
    }

    canonical
}

pub fn attach_highlights(
    canonical: &mut ExoplanetCanonicalSummary,
    highlights: &HighlightIndex,
    pl_name: &str,
) {
    canonical.highlights = highlights
        .planet(pl_name)
        .into_iter()
        .map(Into::into)
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn uses_default_values_with_all_record_diagnostics() {
        let records = vec![
            json!({
                "default_flag": 1,
                "hostname": "Kepler-10",
                "discoverymethod": "Transit",
                "disc_year": 2011,
                "pl_orbper": 0.837,
                "pl_rade": 1.47,
                "pl_bmasse": 3.33,
                "pl_dens": null,
                "pl_orbsmax": 0.0168,
                "pl_eqt": 2169.0
            }),
            json!({
                "hostname": "Kepler-10",
                "discoverymethod": "Transit",
                "disc_year": 2011,
                "pl_orbper": 0.837,
                "pl_rade": 1.19,
                "pl_bmasse": 2.91,
                "pl_dens": null,
                "pl_orbsmax": 0.0168,
                "pl_eqt": 2169.0
            }),
        ];

        let canonical = build_canonical_exoplanet(&records, &HashMap::new());

        let radius = canonical.radius.as_ref().unwrap();
        assert_eq!(radius.value, 1.47);
        assert_eq!(radius.measurement_count, 2);
        assert_eq!(radius.min, 1.19);
        assert_eq!(radius.max, 1.47);
        assert!(radius.disputed);
        assert_eq!(radius.label, "Radius");

        let hostname = canonical.hostname.as_ref().unwrap();
        assert_eq!(hostname.value, json!("Kepler-10"));
        assert!(!hostname.disputed);

        let discovery = canonical.discovery_method.as_ref().unwrap();
        assert_eq!(discovery.value, "Transit");
        assert_eq!(discovery.counts.len(), 1);
        assert!(!discovery.disputed);

        let year = canonical.discovery_year.as_ref().unwrap();
        assert_eq!(year.value, json!(2011));

        // Missing columns disappear cleanly instead of producing empty cards.
        assert!(canonical.density.is_none());
    }

    #[test]
    fn falls_back_to_pl_masse_when_pl_bmasse_is_absent() {
        let records = vec![json!({
            "default_flag": 1,
            "hostname": "Test d",
            "pl_masse": 5.0
        })];

        let canonical = build_canonical_exoplanet(&records, &HashMap::new());

        let mass = canonical.mass.as_ref().unwrap();
        assert_eq!(mass.key, "pl_masse");
        assert_eq!(mass.value, 5.0);
        assert!(canonical.radius.is_none());
    }

    #[test]
    fn toi_561_b_values_come_from_the_later_default_row() {
        let records = vec![
            json!({
                "default_flag": 0,
                "hostname": "TOI-561",
                "discoverymethod": "Transit",
                "disc_year": 2020,
                "pl_orbper": 0.446578,
                "pl_rade": 1.423,
                "pl_bmasse": 1.59,
                "pl_bmassprov": "Mass",
                "pl_eqt": null,
                "pl_dens": null,
                "pl_orbsmax": 0.01055,
                "pl_refname": "Lacedelli et al. 2021"
            }),
            json!({
                "default_flag": 1,
                "hostname": "TOI-561",
                "discoverymethod": "Transit",
                "disc_year": 2020,
                "pl_orbper": 0.4465697,
                "pl_rade": 1.397,
                "pl_bmasse": 2.02,
                "pl_bmassprov": "Mass",
                "pl_eqt": 2319.0,
                "pl_dens": 4.1,
                "pl_orbsmax": 0.01064,
                "pl_refname": "Piotto et al. 2024"
            }),
            json!({
                "default_flag": 0,
                "hostname": "TOI-561",
                "discoverymethod": "Transit",
                "disc_year": 2020,
                "pl_orbper": 0.4465713,
                "pl_rade": 1.48867,
                "pl_bmasse": null,
                "pl_eqt": 2262.0,
                "pl_dens": null,
                "pl_orbsmax": null,
                "pl_refname": "ExoFOP"
            }),
        ];
        let index =
            exo_core::selection::exoplanet_record_index(&records).unwrap();
        assert_eq!(index, 1);
        assert_eq!(records[index]["pl_refname"], "Piotto et al. 2024");

        let canonical = build_canonical_exoplanet(&records, &HashMap::new());
        let radius = canonical.radius.as_ref().unwrap();
        assert_eq!(radius.value, 1.397);
        assert_eq!(radius.measurement_count, 3);
        assert_eq!(radius.min, 1.397);
        assert_eq!(radius.max, 1.48867);
        assert!(radius.disputed);
        let mass = canonical.mass.as_ref().unwrap();
        assert_eq!(mass.value, 2.02);
        assert_eq!(mass.min, 1.59);
        assert_eq!(mass.max, 2.02);
        assert_eq!(canonical.orbital_period.as_ref().unwrap().value, 0.4465697);
        assert_eq!(
            canonical.equilibrium_temperature.as_ref().unwrap().value,
            2319.0
        );
        assert_eq!(canonical.density.as_ref().unwrap().value, 4.1);
        assert_eq!(canonical.semi_major_axis.as_ref().unwrap().value, 0.01064);
    }

    #[test]
    fn leaves_default_gaps_missing_and_uses_only_same_row_mass_fallback() {
        let rows = vec![
            json!({"default_flag": 0, "pl_rade": 3.0, "pl_bmasse": 40.0, "pl_eqt": 500}),
            json!({"default_flag": 1, "pl_rade": null, "pl_masse": 5.0, "pl_masselim": 1, "pl_refname": "Ref"}),
        ];
        let summary = build_canonical_exoplanet(&rows, &HashMap::new());
        assert!(summary.radius.is_none());
        assert!(summary.equilibrium_temperature.is_none());
        assert_eq!(summary.mass.unwrap().value, 5.0);
        let index = exo_core::selection::exoplanet_record_index(&rows).unwrap();
        assert_eq!(rows[index]["pl_masselim"], 1);
        assert_eq!(rows[index]["pl_refname"], "Ref");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn highlights_reach_detail_data_for_siblings_and_stay_empty_for_sparse_rows()
    {
        use polars::df;

        let df = df! {
            "pl_name" => &["Sibling b", "Sibling c"],
            "hostname" => &["Sibling", "Sibling"],
            "pl_rade" => &[Some(1.2), Some(5.0)],
            "discoverymethod" => &["Transit", "Transit"],
            "disc_year" => &[2020i64, 2020i64],
            "default_flag" => &[1i32, 1i32],
        }
        .unwrap();
        let index = HighlightIndex::build(&df).unwrap();
        let records = vec![json!({
            "default_flag": 1,
            "hostname": "Sibling",
            "pl_rade": 1.2,
            "discoverymethod": "Transit",
            "disc_year": 2020,
        })];
        let mut canonical = build_canonical_exoplanet(&records, &HashMap::new());
        attach_highlights(&mut canonical, &index, "Sibling b");

        assert!(canonical.highlights.iter().any(|highlight| matches!(
            highlight,
            crate::server::functions::PlanetHighlight::RankInSystem {
                metric: crate::server::functions::HighlightMetric::Radius,
                rank: 2,
                of: 2,
            }
        )));
        assert!(canonical.highlights.iter().any(|highlight| matches!(
            highlight,
            crate::server::functions::PlanetHighlight::DiscoveryCohort {
                count: 2,
                year: 2020,
                ..
            }
        )));

        let sparse_df = df! {
            "pl_name" => &["Sparse"],
            "default_flag" => &[1i32],
        }
        .unwrap();
        let sparse_index = HighlightIndex::build(&sparse_df).unwrap();
        let mut sparse = build_canonical_exoplanet(
            &[json!({ "default_flag": 1 })],
            &HashMap::new(),
        );
        attach_highlights(&mut sparse, &sparse_index, "Sparse");
        assert!(sparse.highlights.is_empty());
    }

    #[test]
    fn missing_or_ambiguous_defaults_have_no_adopted_measurements() {
        for rows in [
            vec![json!({"pl_rade": 1.0})],
            vec![
                json!({"default_flag": 1, "pl_rade": 1.0}),
                json!({"default_flag": 1, "pl_rade": 3.0}),
            ],
        ] {
            assert!(
                build_canonical_exoplanet(&rows, &HashMap::new())
                    .radius
                    .is_none()
            );
        }
    }
}
