// Leptos server functions for the application.
// These functions can be called from the client but execute on the server.

use exo_types::metadata::ColumnMetadata;
use leptos::prelude::*;
use leptos::serde_json::Value;
use leptos::server_fn::ServerFnError;
use leptos::server_fn::codec::GetUrl;
use std::collections::HashMap;

#[cfg(feature = "ssr")]
use crate::server::handlers::ApiState;
#[cfg(feature = "ssr")]
use polars::prelude::{AnyValue, Column, DataFrame};

pub(crate) mod catalog_cte;
pub mod details;
pub mod earth_like_planets;
pub mod exomoon_hosts;
pub mod insights;
pub mod news;
pub mod tables;

pub use details::{
    get_exoplanet_detail, get_host_description, get_planets_for_host,
    get_stellar_host_detail,
};
pub use insights::get_insight;
pub use news::{
    NewsArticle, NewsKind, NewsSummary, get_news_article, get_news_list,
};
pub use tables::{get_exoplanets_page, get_stellarhosts_page};

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum WorldRule {
    PulsarTiming,
    MostPlanets,
    Circumbinary,
    Nearest,
    Hottest,
    Largest,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum WorldTarget {
    Exoplanet,
    StellarHost,
}

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct WorldHighlight {
    pub rule: WorldRule,
    pub name: String,
    pub value: String,
    pub target: WorldTarget,
}

/// Statistics data structure for the overview page.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct DataStats {
    pub stellarhosts_total: usize,
    pub exoplanets_total: usize,
    pub avg_stellar_temp: f64,
    pub avg_stellar_distance: f64,
    pub discovery_methods: Vec<(String, usize)>,
    pub planet_size_categories: Vec<(String, usize)>,
    pub planet_mass_bands: Vec<(String, usize)>,
    pub stellar_classes: Vec<(String, usize)>,
    pub planet_temperature_bands: Vec<(String, usize)>,
    pub detection_sources: Vec<(String, usize)>,
    pub discovery_years: Vec<(String, usize)>,
    pub orbital_period_buckets: Vec<(String, usize)>,
    pub data_updated: Option<String>,
    pub recent_planets: Vec<(String, String)>,
    pub worlds: Vec<WorldHighlight>,
}

/// Server function to fetch precomputed overview statistics.
#[server(input = GetUrl)]
pub async fn get_stats() -> Result<DataStats, ServerFnError> {
    let state = expect_context::<ApiState>();
    Ok(state.overview_stats.as_ref().clone())
}

/// Pick the "interesting worlds" highlights once at startup from the loaded tables.
#[cfg(feature = "ssr")]
pub fn compute_world_highlights(
    exoplanets_df: &DataFrame,
    stellarhosts_df: &DataFrame,
) -> Vec<WorldHighlight> {
    let mut worlds = Vec::new();

    if let (Ok(names), Ok(methods)) = (
        exoplanets_df.column("pl_name"),
        exoplanets_df.column("discoverymethod"),
    ) {
        let years = exoplanets_df.column("disc_year").ok();
        let mut best: Option<(f64, String)> = None;
        for idx in 0..names.len().min(methods.len()) {
            let Some(name) = clean_string_at(names, idx) else {
                continue;
            };
            let Some(method) = clean_string_at(methods, idx) else {
                continue;
            };
            if !method.eq_ignore_ascii_case("Pulsar Timing") {
                continue;
            }
            let year = years
                .and_then(|column| number_at(column, idx))
                .unwrap_or(f64::MAX);
            if is_better_min(year, &name, &best) {
                best = Some((year, name));
            }
        }
        if let Some((_, name)) = best {
            worlds.push(WorldHighlight {
                rule: WorldRule::PulsarTiming,
                name,
                value: "Pulsar Timing".to_string(),
                target: WorldTarget::Exoplanet,
            });
        }
    }

    if let (Ok(names), Ok(counts)) = (
        stellarhosts_df.column("hostname"),
        stellarhosts_df.column("sy_pnum"),
    ) {
        let mut best: Option<(f64, String)> = None;
        for idx in 0..names.len().min(counts.len()) {
            let Some(name) = clean_string_at(names, idx) else {
                continue;
            };
            let Some(count) = number_at(counts, idx) else {
                continue;
            };
            if count <= 0.0 {
                continue;
            }
            if is_better_max(count, &name, &best) {
                best = Some((count, name));
            }
        }
        if let Some((count, name)) = best {
            worlds.push(WorldHighlight {
                rule: WorldRule::MostPlanets,
                name,
                value: planets_value(count.round() as i64),
                target: WorldTarget::StellarHost,
            });
        }
    }

    // Circumbinary means the planets orbit both stars (archive `cb_flag = 1`),
    // not merely a multi-star system (`sy_snum > 1`).
    if let (Ok(names), Ok(star_counts), Ok(planet_counts), Ok(cb_flags)) = (
        stellarhosts_df.column("hostname"),
        stellarhosts_df.column("sy_snum"),
        stellarhosts_df.column("sy_pnum"),
        stellarhosts_df.column("cb_flag"),
    ) {
        let mut best: Option<(f64, f64, String)> = None;
        for idx in 0..names
            .len()
            .min(star_counts.len())
            .min(planet_counts.len())
            .min(cb_flags.len())
        {
            if number_at(cb_flags, idx) != Some(1.0) {
                continue;
            }
            let Some(name) = clean_string_at(names, idx) else {
                continue;
            };
            let Some(stars) = number_at(star_counts, idx) else {
                continue;
            };
            if stars <= 1.0 {
                continue;
            }
            let Some(planets) = number_at(planet_counts, idx) else {
                continue;
            };
            if planets < 1.0 {
                continue;
            }
            let replace = match &best {
                None => true,
                Some((best_planets, _, best_name)) => {
                    planets > *best_planets
                        || (planets == *best_planets && name < *best_name)
                }
            };
            if replace {
                best = Some((planets, stars, name));
            }
        }
        if let Some((planets, stars, name)) = best {
            worlds.push(WorldHighlight {
                rule: WorldRule::Circumbinary,
                name,
                value: format!(
                    "{} · {}",
                    stars_value(stars.round() as i64),
                    planets_value(planets.round() as i64)
                ),
                target: WorldTarget::StellarHost,
            });
        }
    }

    if let (Ok(names), Ok(distances)) = (
        stellarhosts_df.column("hostname"),
        stellarhosts_df.column("sy_dist"),
    ) {
        let mut best: Option<(f64, String)> = None;
        for idx in 0..names.len().min(distances.len()) {
            let Some(name) = clean_string_at(names, idx) else {
                continue;
            };
            let Some(distance) = number_at(distances, idx) else {
                continue;
            };
            if distance <= 0.0 {
                continue;
            }
            if is_better_min(distance, &name, &best) {
                best = Some((distance, name));
            }
        }
        if let Some((distance, name)) = best {
            worlds.push(WorldHighlight {
                rule: WorldRule::Nearest,
                name,
                value: format!("{distance:.1} pc"),
                target: WorldTarget::StellarHost,
            });
        }
    }

    if let (Ok(names), Ok(temperatures)) = (
        exoplanets_df.column("pl_name"),
        exoplanets_df.column("pl_eqt"),
    ) {
        let mut best: Option<(f64, String)> = None;
        for idx in 0..names.len().min(temperatures.len()) {
            let Some(name) = clean_string_at(names, idx) else {
                continue;
            };
            let Some(temperature) = number_at(temperatures, idx) else {
                continue;
            };
            if is_better_max(temperature, &name, &best) {
                best = Some((temperature, name));
            }
        }
        if let Some((temperature, name)) = best {
            worlds.push(WorldHighlight {
                rule: WorldRule::Hottest,
                name,
                value: format!("{temperature:.0} K"),
                target: WorldTarget::Exoplanet,
            });
        }
    }

    if let (Ok(names), Ok(radii)) = (
        exoplanets_df.column("pl_name"),
        exoplanets_df.column("pl_rade"),
    ) {
        let mut best: Option<(f64, String)> = None;
        for idx in 0..names.len().min(radii.len()) {
            let Some(name) = clean_string_at(names, idx) else {
                continue;
            };
            let Some(radius) = number_at(radii, idx) else {
                continue;
            };
            if radius <= 0.0 {
                continue;
            }
            if is_better_max(radius, &name, &best) {
                best = Some((radius, name));
            }
        }
        if let Some((radius, name)) = best {
            worlds.push(WorldHighlight {
                rule: WorldRule::Largest,
                name,
                value: format!("{radius:.2} R⊕"),
                target: WorldTarget::Exoplanet,
            });
        }
    }

    worlds
}

#[cfg(feature = "ssr")]
fn clean_string_at(column: &Column, idx: usize) -> Option<String> {
    let value = match column.get(idx).ok()? {
        AnyValue::String(value) => value.to_string(),
        AnyValue::StringOwned(value) => value.as_str().to_string(),
        _ => return None,
    };
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

#[cfg(feature = "ssr")]
fn number_at(column: &Column, idx: usize) -> Option<f64> {
    let value = match column.get(idx).ok()? {
        AnyValue::Float64(value) => value,
        AnyValue::Float32(value) => value as f64,
        AnyValue::Int64(value) => value as f64,
        AnyValue::Int32(value) => value as f64,
        AnyValue::Int16(value) => value as f64,
        AnyValue::Int8(value) => value as f64,
        AnyValue::UInt64(value) => value as f64,
        AnyValue::UInt32(value) => value as f64,
        AnyValue::UInt16(value) => value as f64,
        AnyValue::UInt8(value) => value as f64,
        _ => return None,
    };
    value.is_finite().then_some(value)
}

#[cfg(feature = "ssr")]
fn is_better_max(value: f64, name: &str, best: &Option<(f64, String)>) -> bool {
    match best {
        None => true,
        Some((best_value, best_name)) => {
            value > *best_value
                || (value == *best_value && name < best_name.as_str())
        }
    }
}

#[cfg(feature = "ssr")]
fn is_better_min(value: f64, name: &str, best: &Option<(f64, String)>) -> bool {
    match best {
        None => true,
        Some((best_value, best_name)) => {
            value < *best_value
                || (value == *best_value && name < best_name.as_str())
        }
    }
}

#[cfg(feature = "ssr")]
fn planets_value(count: i64) -> String {
    if count == 1 {
        "1 planet".to_string()
    } else {
        format!("{count} planets")
    }
}

#[cfg(feature = "ssr")]
fn stars_value(count: i64) -> String {
    if count == 1 {
        "1 star".to_string()
    } else {
        format!("{count} stars")
    }
}

/// Table data structure for paginated table-like responses.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct TableData {
    pub rows: Vec<Value>,
    pub columns: Vec<String>,
    pub total: usize,
    pub total_all: usize,
    pub page: usize,
    pub limit: usize,
}

/// Stellar host detail data structure.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct StellarHostDetail {
    #[serde(default)]
    pub selected_record_index: Option<usize>,
    pub hostname: String,
    pub identity: HostIdentity,
    pub system: HostSystemSummary,
    pub star: HostStarSummary,
    pub provenance: HostProvenanceSummary,
    pub records: Vec<Value>,
    pub provenance_columns: Vec<String>,
    pub metadata: HashMap<String, ColumnMetadata>,
}

/// Planets for a stellar host.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct HostPlanets {
    pub hostname: String,
    pub planets: Vec<Value>,
    pub columns: Vec<String>,
    pub metadata: HashMap<String, ColumnMetadata>,
}

/// Exoplanet detail data structure.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct ExoplanetDetail {
    #[serde(default)]
    pub selected_record_index: Option<usize>,
    pub pl_name: String,
    pub canonical: ExoplanetCanonicalSummary,
    pub records: Vec<Value>,
    pub metadata: HashMap<String, ColumnMetadata>,
}

/// Adopted planet values from the unique default row, with all-record diagnostics.
#[derive(Clone, Debug, Default, serde::Deserialize, serde::Serialize)]
pub struct ExoplanetCanonicalSummary {
    pub hostname: Option<StableValueSummary>,
    pub discovery_method: Option<CategoricalFieldSummary>,
    pub discovery_year: Option<StableValueSummary>,
    pub orbital_period: Option<NumericFieldSummary>,
    pub semi_major_axis: Option<NumericFieldSummary>,
    pub radius: Option<NumericFieldSummary>,
    pub mass: Option<NumericFieldSummary>,
    pub density: Option<NumericFieldSummary>,
    pub equilibrium_temperature: Option<NumericFieldSummary>,
    #[serde(default)]
    pub highlights: Vec<PlanetHighlight>,
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct HostIdentity {
    pub hostname: String,
    pub aliases: HashMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Default, serde::Deserialize, serde::Serialize)]
pub struct HostSystemSummary {
    pub planet_count: Option<StableValueSummary>,
    pub star_count: Option<StableValueSummary>,
    pub moon_count: Option<StableValueSummary>,
    pub distance: Option<NumericFieldSummary>,
    pub parallax: Option<NumericFieldSummary>,
    #[serde(default)]
    pub highlights: Vec<HostHighlight>,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize,
)]
pub enum HighlightMetric {
    Radius,
    Mass,
    OrbitalPeriod,
    EquilibriumTemperature,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub enum PlanetHighlight {
    RankInSystem {
        metric: HighlightMetric,
        rank: usize,
        of: usize,
    },
    CatalogPercentile {
        metric: HighlightMetric,
        percentile: u8,
    },
    DiscoveryCohort {
        method: String,
        year: i32,
        count: usize,
    },
    SizeClass {
        class: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub enum HostHighlight {
    PlanetCountRank {
        planets: usize,
        hosts_with_at_least: usize,
    },
    DistancePercentile {
        percentile: u8,
    },
    TemperaturePercentile {
        percentile: u8,
    },
}

#[cfg(feature = "ssr")]
impl From<exo_core::highlights::Metric> for HighlightMetric {
    fn from(metric: exo_core::highlights::Metric) -> Self {
        match metric {
            exo_core::highlights::Metric::Radius => Self::Radius,
            exo_core::highlights::Metric::Mass => Self::Mass,
            exo_core::highlights::Metric::OrbitalPeriod => Self::OrbitalPeriod,
            exo_core::highlights::Metric::EquilibriumTemperature => {
                Self::EquilibriumTemperature
            }
        }
    }
}

#[cfg(feature = "ssr")]
impl From<exo_core::highlights::PlanetHighlight> for PlanetHighlight {
    fn from(highlight: exo_core::highlights::PlanetHighlight) -> Self {
        match highlight {
            exo_core::highlights::PlanetHighlight::RankInSystem {
                metric,
                rank,
                of,
            } => Self::RankInSystem {
                metric: metric.into(),
                rank,
                of,
            },
            exo_core::highlights::PlanetHighlight::CatalogPercentile {
                metric,
                percentile,
            } => Self::CatalogPercentile {
                metric: metric.into(),
                percentile,
            },
            exo_core::highlights::PlanetHighlight::DiscoveryCohort {
                method,
                year,
                count,
            } => Self::DiscoveryCohort {
                method,
                year,
                count,
            },
            exo_core::highlights::PlanetHighlight::SizeClass { class } => {
                Self::SizeClass {
                    class: class.to_string(),
                }
            }
        }
    }
}

#[cfg(feature = "ssr")]
impl From<exo_core::highlights::HostHighlight> for HostHighlight {
    fn from(highlight: exo_core::highlights::HostHighlight) -> Self {
        match highlight {
            exo_core::highlights::HostHighlight::PlanetCountRank {
                planets,
                hosts_with_at_least,
            } => Self::PlanetCountRank {
                planets,
                hosts_with_at_least,
            },
            exo_core::highlights::HostHighlight::DistancePercentile {
                percentile,
            } => Self::DistancePercentile { percentile },
            exo_core::highlights::HostHighlight::TemperaturePercentile {
                percentile,
            } => Self::TemperaturePercentile { percentile },
        }
    }
}

#[derive(Clone, Debug, Default, serde::Deserialize, serde::Serialize)]
pub struct HostStarSummary {
    pub spectype: Option<CategoricalFieldSummary>,
    pub teff: Option<NumericFieldSummary>,
    pub mass: Option<NumericFieldSummary>,
    pub radius: Option<NumericFieldSummary>,
    pub age: Option<NumericFieldSummary>,
    pub luminosity: Option<NumericFieldSummary>,
    pub metallicity: Option<NumericFieldSummary>,
    pub logg: Option<NumericFieldSummary>,
    /// How the canonical source row was chosen for the adopted host values.
    #[serde(default)]
    pub selection: Option<HostRecordSelection>,
}

/// Minimal selection rationale exposed to detail pages for the adopted row.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct HostRecordSelection {
    pub populated_fields: usize,
    pub total_fields: usize,
    pub tied_best_rows: usize,
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct NumericFieldSummary {
    pub key: String,
    pub label: String,
    pub unit: Option<String>,
    pub value: f64,
    pub measurement_count: usize,
    pub distinct_count: usize,
    pub min: f64,
    pub max: f64,
    pub disputed: bool,
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct StableValueSummary {
    pub key: String,
    pub label: String,
    pub unit: Option<String>,
    pub value: Value,
    pub distinct_values: Vec<Value>,
    pub disputed: bool,
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct CategoricalValueCount {
    pub value: String,
    pub count: usize,
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct CategoricalFieldSummary {
    pub key: String,
    pub label: String,
    pub value: String,
    pub counts: Vec<CategoricalValueCount>,
    pub disputed: bool,
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct ProvenanceStat {
    pub key: String,
    pub label: String,
    pub measurement_count: usize,
    pub distinct_count: usize,
    pub disputed: bool,
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct HostProvenanceSummary {
    pub record_count: usize,
    pub stellar_refs: Vec<String>,
    pub system_refs: Vec<String>,
    pub key_field_stats: Vec<ProvenanceStat>,
}
