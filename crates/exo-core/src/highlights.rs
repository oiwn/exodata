//! Page-specific, catalog-backed highlights for planets and their hosts.
//!
//! All facts are derived from canonical (`default_flag == 1`) exoplanet rows.
//! A fact whose input is missing is omitted rather than defaulted.

use crate::tables::overview::planet_size_class;
use polars::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Metric {
    Radius,
    Mass,
    OrbitalPeriod,
    EquilibriumTemperature,
}

impl Metric {
    const ALL: [Self; 4] = [
        Self::Radius,
        Self::Mass,
        Self::OrbitalPeriod,
        Self::EquilibriumTemperature,
    ];
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum PlanetHighlight {
    /// Competition rank within the planet's system, `1` = largest/heaviest/
    /// longest/hottest among planets with that metric present.
    RankInSystem {
        metric: Metric,
        rank: usize,
        of: usize,
    },
    /// Percentage of catalog planets with a strictly lower value.
    CatalogPercentile {
        metric: Metric,
        percentile: u8,
    },
    /// Number of catalog planets discovered by this method in this year.
    DiscoveryCohort {
        method: String,
        year: i32,
        count: usize,
    },
    SizeClass {
        class: &'static str,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum HostHighlight {
    /// Number of canonical planets hosted, and how many hosts have at least
    /// that many planets.
    PlanetCountRank {
        planets: usize,
        hosts_with_at_least: usize,
    },
    /// Percentage of hosts with a strictly greater distance.
    DistancePercentile { percentile: u8 },
    /// Percentage of hosts with a strictly lower effective temperature.
    TemperaturePercentile { percentile: u8 },
}

#[derive(Debug, Default)]
pub struct HighlightIndex {
    planets: HashMap<String, Vec<PlanetHighlight>>,
    hosts: HashMap<String, Vec<HostHighlight>>,
}

#[derive(Debug)]
struct PlanetRow {
    name: String,
    hostname: Option<String>,
    radius: Option<f64>,
    mass: Option<f64>,
    period: Option<f64>,
    equilibrium_temperature: Option<f64>,
    method: Option<String>,
    year: Option<i32>,
    distance: Option<f64>,
    stellar_temperature: Option<f64>,
}

impl PlanetRow {
    fn metric(&self, metric: Metric) -> Option<f64> {
        match metric {
            Metric::Radius => self.radius,
            Metric::Mass => self.mass,
            Metric::OrbitalPeriod => self.period,
            Metric::EquilibriumTemperature => self.equilibrium_temperature,
        }
    }
}

#[derive(Debug, Default)]
struct HostRow {
    planets: usize,
    distance: Option<f64>,
    stellar_temperature: Option<f64>,
}

impl HighlightIndex {
    pub fn build(exoplanets: &DataFrame) -> PolarsResult<Self> {
        let planets = canonical_planets(exoplanets);

        let mut planet_highlights: Vec<Vec<PlanetHighlight>> =
            vec![Vec::new(); planets.len()];

        // Rank within each multi-planet system.
        let mut systems: HashMap<&str, Vec<usize>> = HashMap::new();
        for (index, planet) in planets.iter().enumerate() {
            if let Some(hostname) = planet.hostname.as_deref() {
                systems.entry(hostname).or_default().push(index);
            }
        }
        for members in systems.values() {
            if members.len() < 2 {
                continue;
            }
            for metric in Metric::ALL {
                let present: Vec<(usize, f64)> = members
                    .iter()
                    .filter_map(|&index| {
                        planets[index].metric(metric).map(|value| (index, value))
                    })
                    .collect();
                if present.len() < 2 {
                    continue;
                }
                for &(index, value) in &present {
                    let greater = present
                        .iter()
                        .filter(|&&(_, other)| other > value)
                        .count();
                    planet_highlights[index].push(
                        PlanetHighlight::RankInSystem {
                            metric,
                            rank: greater + 1,
                            of: present.len(),
                        },
                    );
                }
            }
        }

        // Catalog percentiles per metric.
        let totals: [usize; 4] = Metric::ALL.map(|metric| {
            planets
                .iter()
                .filter(|planet| planet.metric(metric).is_some())
                .count()
        });
        for (index, planet) in planets.iter().enumerate() {
            for (slot, metric) in Metric::ALL.into_iter().enumerate() {
                let Some(value) = planet.metric(metric) else {
                    continue;
                };
                let total = totals[slot];
                if total < 2 {
                    continue;
                }
                let lower = planets
                    .iter()
                    .filter(|other| {
                        other.metric(metric).is_some_and(|other| other < value)
                    })
                    .count();
                planet_highlights[index].push(
                    PlanetHighlight::CatalogPercentile {
                        metric,
                        percentile: percentile_rank(lower, total - 1),
                    },
                );
            }
        }

        // Discovery cohorts.
        let mut cohorts: HashMap<(&str, i32), usize> = HashMap::new();
        for planet in &planets {
            if let (Some(method), Some(year)) =
                (planet.method.as_deref(), planet.year)
            {
                *cohorts.entry((method, year)).or_insert(0) += 1;
            }
        }
        for (index, planet) in planets.iter().enumerate() {
            let (Some(method), Some(year)) =
                (planet.method.as_ref(), planet.year)
            else {
                continue;
            };
            let count =
                cohorts.get(&(method.as_str(), year)).copied().unwrap_or(0);
            planet_highlights[index].push(PlanetHighlight::DiscoveryCohort {
                method: method.clone(),
                year,
                count,
            });
        }

        // Size classes.
        for (index, planet) in planets.iter().enumerate() {
            if let Some(radius) = planet.radius {
                planet_highlights[index].push(PlanetHighlight::SizeClass {
                    class: planet_size_class(radius),
                });
            }
        }

        // Host aggregates from canonical planet rows.
        let mut host_rows: HashMap<String, HostRow> = HashMap::new();
        for planet in &planets {
            let Some(hostname) = planet.hostname.as_ref() else {
                continue;
            };
            let host = host_rows.entry(hostname.clone()).or_default();
            host.planets += 1;
            if host.distance.is_none() {
                host.distance = planet.distance;
            }
            if host.stellar_temperature.is_none() {
                host.stellar_temperature = planet.stellar_temperature;
            }
        }

        let valid_distances = host_rows
            .values()
            .filter(|host| host.distance.is_some())
            .count();
        let valid_temperatures = host_rows
            .values()
            .filter(|host| host.stellar_temperature.is_some())
            .count();

        let mut host_highlights: HashMap<String, Vec<HostHighlight>> =
            HashMap::new();
        for (hostname, host) in &host_rows {
            let mut facts = Vec::new();
            let hosts_with_at_least = host_rows
                .values()
                .filter(|other| other.planets >= host.planets)
                .count();
            facts.push(HostHighlight::PlanetCountRank {
                planets: host.planets,
                hosts_with_at_least,
            });

            if let Some(distance) = host.distance
                && valid_distances >= 2
            {
                let farther = host_rows
                    .values()
                    .filter(|other| other.distance.is_some_and(|d| d > distance))
                    .count();
                facts.push(HostHighlight::DistancePercentile {
                    percentile: percentile_rank(farther, valid_distances - 1),
                });
            }

            if let Some(temperature) = host.stellar_temperature
                && valid_temperatures >= 2
            {
                let cooler = host_rows
                    .values()
                    .filter(|other| {
                        other.stellar_temperature.is_some_and(|t| t < temperature)
                    })
                    .count();
                facts.push(HostHighlight::TemperaturePercentile {
                    percentile: percentile_rank(cooler, valid_temperatures - 1),
                });
            }

            host_highlights.insert(hostname.clone(), facts);
        }

        let planet_map = planets
            .into_iter()
            .enumerate()
            .map(|(index, planet)| {
                (planet.name, std::mem::take(&mut planet_highlights[index]))
            })
            .collect();

        Ok(Self {
            planets: planet_map,
            hosts: host_highlights,
        })
    }

    pub fn planet(&self, pl_name: &str) -> Vec<PlanetHighlight> {
        self.planets.get(pl_name).cloned().unwrap_or_default()
    }

    pub fn host(&self, hostname: &str) -> Vec<HostHighlight> {
        self.hosts.get(hostname).cloned().unwrap_or_default()
    }
}

fn percentile_rank(below: usize, others: usize) -> u8 {
    if others == 0 {
        return 0;
    }
    let rounded = (below * 100 + others / 2) / others;
    rounded.min(100) as u8
}

fn canonical_planets(df: &DataFrame) -> Vec<PlanetRow> {
    let pl_name_col = df.column("pl_name").ok();
    let default_flag_col = df.column("default_flag").ok();
    let hostname_col = df.column("hostname").ok();
    let radius_col = df.column("pl_rade").ok();
    let mass_col = df.column("pl_bmasse").ok();
    let period_col = df.column("pl_orbper").ok();
    let temperature_col = df.column("pl_eqt").ok();
    let method_col = df.column("discoverymethod").ok();
    let year_col = df.column("disc_year").ok();
    let distance_col = df.column("sy_dist").ok();
    let stellar_temperature_col = df.column("st_teff").ok();

    let Some(default_flag_col) = default_flag_col else {
        return Vec::new();
    };
    let Some(pl_name_col) = pl_name_col else {
        return Vec::new();
    };

    let mut planets = Vec::new();
    let mut seen = HashSet::new();
    for row_idx in 0..df.height() {
        if !is_default(default_flag_col, row_idx) {
            continue;
        }
        let Some(name) = string_value_at(pl_name_col, row_idx) else {
            continue;
        };
        if name.is_empty() || !seen.insert(name.clone()) {
            continue;
        }
        let hostname = hostname_col
            .and_then(|col| string_value_at(col, row_idx))
            .and_then(|value| {
                let trimmed = value.trim();
                (!trimmed.is_empty()).then(|| trimmed.to_owned())
            });
        let method = method_col
            .and_then(|col| string_value_at(col, row_idx))
            .and_then(|value| {
                let trimmed = value.trim();
                (!trimmed.is_empty()).then(|| trimmed.to_owned())
            });
        planets.push(PlanetRow {
            name,
            hostname,
            radius: finite_value(radius_col, row_idx),
            mass: finite_value(mass_col, row_idx),
            period: finite_value(period_col, row_idx),
            equilibrium_temperature: finite_value(temperature_col, row_idx),
            method,
            year: year_col.and_then(|col| year_value_at(col, row_idx)),
            distance: finite_value(distance_col, row_idx),
            stellar_temperature: finite_value(stellar_temperature_col, row_idx),
        });
    }
    planets
}

fn finite_value(col: Option<&Column>, row_idx: usize) -> Option<f64> {
    let col = col?;
    let value = float_value_at(col, row_idx)?;
    value.is_finite().then_some(value)
}

fn is_default(col: &Column, row_idx: usize) -> bool {
    match col.get(row_idx) {
        Ok(AnyValue::Boolean(value)) => value,
        Ok(AnyValue::Int64(value)) => value == 1,
        Ok(AnyValue::Int32(value)) => value == 1,
        Ok(AnyValue::Int16(value)) => value == 1,
        Ok(AnyValue::Int8(value)) => value == 1,
        Ok(AnyValue::UInt64(value)) => value == 1,
        Ok(AnyValue::UInt32(value)) => value == 1,
        Ok(AnyValue::UInt16(value)) => value == 1,
        Ok(AnyValue::UInt8(value)) => value == 1,
        Ok(AnyValue::Float64(value)) => value == 1.0,
        Ok(AnyValue::Float32(value)) => value == 1.0,
        _ => false,
    }
}

fn string_value_at(col: &Column, row_idx: usize) -> Option<String> {
    match col.get(row_idx).ok()? {
        AnyValue::String(value) => Some(value.to_string()),
        AnyValue::StringOwned(value) => Some(value.as_str().to_string()),
        _ => None,
    }
}

fn float_value_at(col: &Column, row_idx: usize) -> Option<f64> {
    match col.get(row_idx).ok()? {
        AnyValue::Float64(value) => Some(value),
        AnyValue::Float32(value) => Some(value as f64),
        AnyValue::Int64(value) => Some(value as f64),
        AnyValue::Int32(value) => Some(value as f64),
        AnyValue::UInt64(value) => Some(value as f64),
        AnyValue::UInt32(value) => Some(value as f64),
        _ => None,
    }
}

fn year_value_at(col: &Column, row_idx: usize) -> Option<i32> {
    match col.get(row_idx) {
        Ok(AnyValue::Int64(value)) => i32::try_from(value).ok(),
        Ok(AnyValue::Int32(value)) => Some(value),
        Ok(AnyValue::Int16(value)) => Some(value as i32),
        Ok(AnyValue::UInt64(value)) => i32::try_from(value).ok(),
        Ok(AnyValue::UInt32(value)) => i32::try_from(value).ok(),
        Ok(AnyValue::Float64(value)) if value.fract() == 0.0 => {
            Some(value as i32)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use polars::df;

    #[derive(Default)]
    struct Row {
        name: Option<&'static str>,
        host: Option<&'static str>,
        radius: Option<f64>,
        mass: Option<f64>,
        period: Option<f64>,
        temperature: Option<f64>,
        method: Option<&'static str>,
        year: Option<i32>,
        distance: Option<f64>,
        stellar_temperature: Option<f64>,
        default_flag: Option<i32>,
    }

    fn row(name: &'static str, host: &'static str) -> Row {
        Row {
            name: Some(name),
            host: Some(host),
            default_flag: Some(1),
            ..Row::default()
        }
    }

    fn frame(rows: &[Row]) -> DataFrame {
        df!(
            "pl_name" => rows.iter().map(|r| r.name).collect::<Vec<_>>(),
            "hostname" => rows.iter().map(|r| r.host).collect::<Vec<_>>(),
            "pl_rade" => rows.iter().map(|r| r.radius).collect::<Vec<_>>(),
            "pl_bmasse" => rows.iter().map(|r| r.mass).collect::<Vec<_>>(),
            "pl_orbper" => rows.iter().map(|r| r.period).collect::<Vec<_>>(),
            "pl_eqt" => rows.iter().map(|r| r.temperature).collect::<Vec<_>>(),
            "discoverymethod" => rows.iter().map(|r| r.method).collect::<Vec<_>>(),
            "disc_year" => rows.iter().map(|r| r.year).collect::<Vec<_>>(),
            "sy_pnum" => rows.iter().map(|_| Some(1i64)).collect::<Vec<_>>(),
            "sy_dist" => rows.iter().map(|r| r.distance).collect::<Vec<_>>(),
            "st_teff" => rows
                .iter()
                .map(|r| r.stellar_temperature)
                .collect::<Vec<_>>(),
            "default_flag" => rows
                .iter()
                .map(|r| r.default_flag)
                .collect::<Vec<_>>(),
        )
        .unwrap()
    }

    fn rank(
        highlights: &[PlanetHighlight],
        metric: Metric,
    ) -> Option<(usize, usize)> {
        highlights.iter().find_map(|highlight| match highlight {
            PlanetHighlight::RankInSystem {
                metric: m,
                rank,
                of,
            } if *m == metric => Some((*rank, *of)),
            _ => None,
        })
    }

    fn percentile(highlights: &[PlanetHighlight], metric: Metric) -> Option<u8> {
        highlights.iter().find_map(|highlight| match highlight {
            PlanetHighlight::CatalogPercentile {
                metric: m,
                percentile,
            } if *m == metric => Some(*percentile),
            _ => None,
        })
    }

    #[test]
    fn ties_use_competition_ranking() {
        let mut a = row("A", "H");
        a.radius = Some(10.0);
        let mut b = row("B", "H");
        b.radius = Some(10.0);
        let mut c = row("C", "H");
        c.radius = Some(5.0);
        let index = HighlightIndex::build(&frame(&[a, b, c])).unwrap();

        assert_eq!(rank(&index.planet("A"), Metric::Radius), Some((1, 3)));
        assert_eq!(rank(&index.planet("B"), Metric::Radius), Some((1, 3)));
        assert_eq!(rank(&index.planet("C"), Metric::Radius), Some((3, 3)));
    }

    #[test]
    fn missing_values_skip_facts() {
        let mut a = row("A", "H");
        a.radius = Some(4.0);
        let mut b = row("B", "H");
        b.radius = None;
        b.mass = Some(2.0);
        let mut c = row("C", "H");
        c.radius = Some(1.0);
        c.mass = Some(1.0);
        let index = HighlightIndex::build(&frame(&[a, b, c])).unwrap();

        let b_facts = index.planet("B");
        assert_eq!(rank(&b_facts, Metric::Radius), None);
        assert_eq!(percentile(&b_facts, Metric::Radius), None);
        assert!(
            !b_facts
                .iter()
                .any(|f| matches!(f, PlanetHighlight::SizeClass { .. }))
        );
        // Mass is present in only two of three system planets.
        assert_eq!(rank(&b_facts, Metric::Mass), Some((1, 2)));
        assert_eq!(rank(&index.planet("A"), Metric::Radius), Some((1, 2)));
        assert_eq!(percentile(&index.planet("A"), Metric::Radius), Some(100));
        assert_eq!(percentile(&index.planet("C"), Metric::Radius), Some(0));

        let mut solo = row("Solo", "S");
        solo.radius = Some(2.0);
        solo.distance = Some(10.0);
        solo.stellar_temperature = Some(5000.0);
        let single = HighlightIndex::build(&frame(&[solo])).unwrap();
        let facts = single.planet("Solo");
        assert_eq!(rank(&facts, Metric::Radius), None);
        assert_eq!(percentile(&facts, Metric::Radius), None);
        assert!(facts.iter().any(|f| matches!(
            f,
            PlanetHighlight::SizeClass {
                class: "Super-Earth"
            }
        )));
        assert_eq!(
            single.host("S"),
            vec![HostHighlight::PlanetCountRank {
                planets: 1,
                hosts_with_at_least: 1,
            }]
        );
    }

    #[test]
    fn siblings_get_different_highlights() {
        let mut a = row("A", "H");
        a.radius = Some(1.2);
        a.mass = Some(10.0);
        a.period = Some(100.0);
        a.temperature = Some(300.0);
        a.method = Some("Transit");
        a.year = Some(2020);
        let mut b = row("B", "H");
        b.radius = Some(5.0);
        b.mass = Some(1.0);
        b.period = Some(10.0);
        b.temperature = Some(900.0);
        b.method = Some("Transit");
        b.year = Some(2020);
        let index = HighlightIndex::build(&frame(&[a, b])).unwrap();

        let a_facts = index.planet("A");
        let b_facts = index.planet("B");
        assert_eq!(rank(&a_facts, Metric::Radius), Some((2, 2)));
        assert_eq!(rank(&b_facts, Metric::Radius), Some((1, 2)));
        assert_eq!(rank(&a_facts, Metric::Mass), Some((1, 2)));
        assert_eq!(rank(&b_facts, Metric::Mass), Some((2, 2)));
        assert_eq!(rank(&a_facts, Metric::OrbitalPeriod), Some((1, 2)));
        assert_eq!(rank(&b_facts, Metric::EquilibriumTemperature), Some((1, 2)));
        assert!(a_facts.contains(&PlanetHighlight::DiscoveryCohort {
            method: "Transit".to_string(),
            year: 2020,
            count: 2,
        }));
        assert!(b_facts.contains(&PlanetHighlight::SizeClass {
            class: "Jupiter-like",
        }));
    }

    #[test]
    fn non_default_rows_are_ignored() {
        let mut a = row("A", "H");
        a.radius = Some(2.0);
        a.method = Some("Transit");
        a.year = Some(2020);
        let mut b = row("B", "H");
        b.radius = Some(3.0);
        b.method = Some("Transit");
        b.year = Some(2020);
        let mut extra = row("A", "H");
        extra.default_flag = Some(0);
        extra.radius = Some(1000.0);
        extra.method = Some("Imaging");
        extra.year = Some(1999);
        let index = HighlightIndex::build(&frame(&[a, b, extra])).unwrap();

        let a_facts = index.planet("A");
        assert_eq!(rank(&a_facts, Metric::Radius), Some((2, 2)));
        assert_eq!(percentile(&a_facts, Metric::Radius), Some(0));
        assert!(a_facts.contains(&PlanetHighlight::DiscoveryCohort {
            method: "Transit".to_string(),
            year: 2020,
            count: 2,
        }));
        assert!(!a_facts.iter().any(|f| matches!(
            f,
            PlanetHighlight::DiscoveryCohort { method, .. } if method == "Imaging"
        )));
        assert_eq!(
            index.host("H"),
            vec![HostHighlight::PlanetCountRank {
                planets: 2,
                hosts_with_at_least: 1,
            }]
        );
    }

    #[test]
    fn percentile_edges_are_zero_and_hundred() {
        let mut rows = Vec::new();
        for (name, radius) in [("A", 1.0), ("B", 2.0), ("C", 3.0), ("D", 4.0)] {
            let mut r = row(name, "H");
            r.radius = Some(radius);
            rows.push(r);
        }
        let index = HighlightIndex::build(&frame(&rows)).unwrap();
        assert_eq!(percentile(&index.planet("A"), Metric::Radius), Some(0));
        assert_eq!(percentile(&index.planet("D"), Metric::Radius), Some(100));

        // Ties do not count as lower values.
        let mut tied = rows;
        tied[3].radius = Some(3.0);
        let index = HighlightIndex::build(&frame(&tied)).unwrap();
        assert_eq!(percentile(&index.planet("C"), Metric::Radius), Some(67));
        assert_eq!(percentile(&index.planet("D"), Metric::Radius), Some(67));
    }

    #[test]
    fn host_percentiles_and_counts() {
        let mut a = row("A", "Near");
        a.radius = Some(1.0);
        a.distance = Some(10.0);
        a.stellar_temperature = Some(6000.0);
        let mut b = row("B", "Far");
        b.radius = Some(1.0);
        b.distance = Some(100.0);
        b.stellar_temperature = Some(4000.0);
        let mut c = row("C", "Far");
        c.radius = Some(1.0);
        c.distance = Some(100.0);
        c.stellar_temperature = Some(4000.0);
        let index = HighlightIndex::build(&frame(&[a, b, c])).unwrap();

        // Nearest host has all other hosts farther away; hottest has cooler.
        assert_eq!(
            index.host("Near"),
            vec![
                HostHighlight::PlanetCountRank {
                    planets: 1,
                    hosts_with_at_least: 2,
                },
                HostHighlight::DistancePercentile { percentile: 100 },
                HostHighlight::TemperaturePercentile { percentile: 100 },
            ]
        );
        assert_eq!(
            index.host("Far"),
            vec![
                HostHighlight::PlanetCountRank {
                    planets: 2,
                    hosts_with_at_least: 1,
                },
                HostHighlight::DistancePercentile { percentile: 0 },
                HostHighlight::TemperaturePercentile { percentile: 0 },
            ]
        );
    }
}
