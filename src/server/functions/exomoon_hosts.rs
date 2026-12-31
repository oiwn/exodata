use leptos::prelude::*;
use leptos::server_fn::ServerFnError;
use leptos::server_fn::codec::GetUrl;

use super::catalog_cte::filled_planets_cte;

#[cfg(feature = "ssr")]
use crate::server::{data::sql::execute_catalog_sql, handlers::ApiState};

/// Giant planets on wide orbits around stars that are not evolved. The light
/// cut is applied afterwards, in `to_host`.
/// Mass prefers a true measurement (`pl_bmassprov = 'Mass'`, not an upper
/// limit), falling back to M sin i when only that is available. Ages that are
/// only limits are ignored; the host table fills ages the planet table lacks.
pub const HOSTS_QUERY: &str = concat!(
    filled_planets_cte!(),
    ",
planet_extra AS (
  SELECT pl_name AS extra_name,
    COALESCE(
      MAX(CASE WHEN default_flag = 1 AND st_agelim = 0 THEN st_age END),
      AVG(CASE WHEN st_agelim = 0 THEN st_age END)) AS planet_age,
    MAX(cb_flag) AS circumbinary
  FROM exoplanets
  GROUP BY pl_name
),
host_ages AS (
  SELECT hostname AS age_hostname,
    AVG(CASE WHEN st_agelim = 0 THEN st_age END) AS host_age
  FROM stellarhosts
  GROUP BY hostname
),
candidates AS (
  SELECT name, hostname, temperature, stellar_radius, stellar_mass,
    orbital_separation, eccentricity, planet_radius,
    COALESCE(planet_mass, msini_mass) AS host_planet_mass,
    CASE WHEN planet_mass IS NULL AND msini_mass IS NOT NULL THEN 1 ELSE 0 END AS mass_is_minimum,
    COALESCE(planet_age, host_age) AS age, circumbinary, distance
  FROM filled
  LEFT JOIN planet_extra ON filled.name = planet_extra.extra_name
  LEFT JOIN host_ages ON filled.hostname = host_ages.age_hostname
  WHERE temperature > 0
    AND stellar_radius > 0
    AND stellar_radius < 1.5
    AND stellar_mass >= 0.6
    AND orbital_separation >= 0.6
    AND eccentricity <= 0.5
)
SELECT name, hostname, temperature, stellar_radius, stellar_mass,
  orbital_separation, eccentricity,
  host_planet_mass AS planet_mass, mass_is_minimum, age, circumbinary, distance
FROM candidates
WHERE (
    (planet_radius IS NOT NULL AND planet_radius >= 6)
    OR (planet_radius IS NULL AND host_planet_mass >= 30)
  )
  AND host_planet_mass <= 4132
ORDER BY name"
);

#[cfg(feature = "ssr")]
const COUNTS_QUERY: &str = concat!(
    filled_planets_cte!(),
    "
SELECT COUNT(CASE WHEN (
    (planet_radius IS NOT NULL AND planet_radius >= 6)
    OR (planet_radius IS NULL AND COALESCE(planet_mass, msini_mass) >= 30)
  ) AND COALESCE(planet_mass, msini_mass) <= 4132 THEN 1 END) AS giants,
  MAX(rowupdate) AS data_updated
FROM filled"
);

/// Minimum system age, in Gyr, for both estimates.
pub const MIN_AGE_GYR: f64 = 2.0;
/// Planet mass (M⊕) whose moons could reach 0.1 M⊕ if moon systems total
/// 1/10,000 of the planet's mass (pessimistic) or twice that (optimistic).
pub const PESSIMISTIC_MIN_MASS: f64 = 1000.0;
pub const OPTIMISTIC_MIN_MASS: f64 = 500.0;

/// The two sets of assumptions behind every count on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estimate {
    Pessimistic,
    Optimistic,
}

/// A giant planet in the optimistic habitable zone.
/// Light is relative to Earth's; Hill radius and stable zone in km.
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ExomoonHost {
    pub name: String,
    pub hostname: String,
    pub orbital_separation: f64,
    /// Orbit-averaged flux, S / sqrt(1 - e²).
    pub insolation: f64,
    /// Inside the narrower, conservative habitable zone.
    pub conservative_zone: bool,
    pub planet_mass: f64,
    /// The mass is M sin i, a lower bound (so the Hill radius is too).
    pub mass_is_minimum: bool,
    /// Gyr.
    pub age: Option<f64>,
    /// Orbits two stars, so the single-star Hill radius is approximate.
    pub circumbinary: bool,
    /// Parsecs.
    pub distance: Option<f64>,
    pub hill_radius_km: f64,
    /// 0.40 of the Hill radius.
    pub stable_zone_km: f64,
}

impl ExomoonHost {
    pub fn right_light(&self, estimate: Estimate) -> bool {
        estimate == Estimate::Optimistic || self.conservative_zone
    }

    /// An unknown age passes only the optimistic estimate.
    pub fn enough_time(&self, estimate: Estimate) -> bool {
        self.age
            .map_or(estimate == Estimate::Optimistic, |age| age >= MIN_AGE_GYR)
    }

    pub fn enough_mass(&self, estimate: Estimate) -> bool {
        let minimum = match estimate {
            Estimate::Pessimistic => PESSIMISTIC_MIN_MASS,
            Estimate::Optimistic => OPTIMISTIC_MIN_MASS,
        };
        self.planet_mass >= minimum
    }

    pub fn passes_all(&self, estimate: Estimate) -> bool {
        self.right_light(estimate)
            && self.enough_time(estimate)
            && self.enough_mass(estimate)
    }
}

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ExomoonHostsData {
    /// Giant planets with a mass (before light, star and orbit cuts).
    pub giants: usize,
    pub data_updated: Option<String>,
    pub planets: Vec<ExomoonHost>,
}

#[cfg(feature = "ssr")]
const EARTH_TO_SUN_MASS: f64 = 3.003e-6;
#[cfg(feature = "ssr")]
const AU_KM: f64 = 1.496e8;

/// Stellar flux relative to Earth's at the orbit: (R/R☉)² (T/5772 K)⁴ / (a/AU)².
#[cfg(feature = "ssr")]
fn bolometric_insolation(
    stellar_radius: f64,
    temperature: f64,
    orbit: f64,
) -> f64 {
    stellar_radius.powi(2) * (temperature / 5772.0).powi(4) / orbit.powi(2)
}

/// Orbit-averaged flux over an eccentric orbit.
#[cfg(feature = "ssr")]
fn orbit_averaged_insolation(flux: f64, eccentricity: f64) -> f64 {
    flux / (1.0 - eccentricity * eccentricity).sqrt()
}

/// Habitable-zone flux limits as (S☉, a, b, c, d) for the polynomial in
/// T - 5780 K (Kopparapu et al. 2014, Table 1). The runaway-greenhouse limit
/// is the one for a 0.1 M⊕ body, matching the moons this page asks about.
#[cfg(feature = "ssr")]
type FluxLimit = [f64; 5];
#[cfg(feature = "ssr")]
const RECENT_VENUS: FluxLimit =
    [1.776, 2.136e-4, 2.533e-8, -1.332e-11, -3.097e-15];
#[cfg(feature = "ssr")]
const RUNAWAY_GREENHOUSE: FluxLimit =
    [0.99, 1.209e-4, 1.404e-8, -7.418e-12, -1.713e-15];
#[cfg(feature = "ssr")]
const MAXIMUM_GREENHOUSE: FluxLimit =
    [0.356, 6.171e-5, 1.698e-9, -3.198e-12, -5.575e-16];
#[cfg(feature = "ssr")]
const EARLY_MARS: FluxLimit = [0.32, 5.547e-5, 1.526e-9, -2.874e-12, -5.011e-16];

#[cfg(feature = "ssr")]
fn flux_limit(limit: FluxLimit, temperature: f64) -> f64 {
    let t = temperature - 5780.0;
    limit.iter().rev().fold(0.0, |sum, factor| sum * t + factor)
}

/// Hill radius in km at periapsis: a(1 - e) cbrt(m / (3 M★)) in km, with
/// masses in Earth and solar units.
#[cfg(feature = "ssr")]
fn hill_radius_km(
    orbit: f64,
    eccentricity: f64,
    planet_mass: f64,
    stellar_mass: f64,
) -> f64 {
    let ratio = planet_mass * EARTH_TO_SUN_MASS / (3.0 * stellar_mass);
    orbit * (1.0 - eccentricity) * ratio.cbrt() * AU_KM
}

#[cfg(feature = "ssr")]
fn stable_zone_km(hill_radius_km: f64) -> f64 {
    0.40 * hill_radius_km
}

#[cfg(feature = "ssr")]
fn round_to(value: f64, places: i32) -> f64 {
    let factor = 10f64.powi(places);
    (value * factor).round() / factor
}

#[cfg(feature = "ssr")]
#[derive(serde::Deserialize)]
struct HostRow {
    name: String,
    hostname: String,
    temperature: f64,
    stellar_radius: f64,
    stellar_mass: f64,
    orbital_separation: f64,
    eccentricity: f64,
    planet_mass: f64,
    mass_is_minimum: i64,
    age: Option<f64>,
    circumbinary: Option<i64>,
    distance: Option<f64>,
}

#[cfg(feature = "ssr")]
#[derive(serde::Deserialize)]
struct CatalogCounts {
    giants: usize,
    data_updated: Option<String>,
}

#[cfg(feature = "ssr")]
fn to_host(row: HostRow) -> Option<ExomoonHost> {
    let flux = bolometric_insolation(
        row.stellar_radius,
        row.temperature,
        row.orbital_separation,
    );
    let insolation = orbit_averaged_insolation(flux, row.eccentricity);
    let within = |inner: FluxLimit, outer: FluxLimit| {
        (flux_limit(outer, row.temperature)..=flux_limit(inner, row.temperature))
            .contains(&insolation)
    };
    if !within(RECENT_VENUS, EARLY_MARS) {
        return None;
    }
    let conservative_zone = within(RUNAWAY_GREENHOUSE, MAXIMUM_GREENHOUSE);
    let hill = hill_radius_km(
        row.orbital_separation,
        row.eccentricity,
        row.planet_mass,
        row.stellar_mass,
    );
    Some(ExomoonHost {
        name: row.name,
        hostname: row.hostname,
        orbital_separation: round_to(row.orbital_separation, 4),
        insolation: round_to(insolation, 3),
        conservative_zone,
        planet_mass: round_to(row.planet_mass, 3),
        mass_is_minimum: row.mass_is_minimum != 0,
        age: row.age,
        circumbinary: row.circumbinary == Some(1),
        distance: row.distance,
        hill_radius_km: hill.round(),
        stable_zone_km: stable_zone_km(hill).round(),
    })
}

#[server(input = GetUrl)]
pub async fn get_exomoon_hosts() -> Result<ExomoonHostsData, ServerFnError> {
    let state = expect_context::<ApiState>();
    let query = |sql: &str, limit| {
        execute_catalog_sql(
            state.stellarhosts_df.clone(),
            state.exoplanets_df.clone(),
            sql.to_owned(),
            limit,
        )
    };
    let (mut counts, matches) = tokio::try_join!(
        query(COUNTS_QUERY, 1),
        query(HOSTS_QUERY, state.exoplanets_df.height()),
    )
    .map_err(|error| -> ServerFnError {
        ServerFnError::ServerError(error.to_string())
    })?;
    let counts: CatalogCounts = serde_json::from_value(
        counts.data.pop().ok_or_else(|| -> ServerFnError {
            ServerFnError::ServerError("Missing catalog counts".to_owned())
        })?,
    )
    .map_err(|error| -> ServerFnError {
        ServerFnError::ServerError(error.to_string())
    })?;
    let rows = matches
        .data
        .into_iter()
        .map(serde_json::from_value::<HostRow>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| -> ServerFnError {
            ServerFnError::ServerError(error.to_string())
        })?;
    let mut planets: Vec<_> = rows.into_iter().filter_map(to_host).collect();
    planets.sort_by(|a, b| {
        a.insolation
            .total_cmp(&b.insolation)
            .then_with(|| a.name.cmp(&b.name))
    });

    Ok(ExomoonHostsData {
        giants: counts.giants,
        data_updated: counts.data_updated,
        planets,
    })
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use std::sync::Arc;

    use polars::prelude::*;

    use super::{
        COUNTS_QUERY, EARLY_MARS, Estimate, HOSTS_QUERY, HostRow, RECENT_VENUS,
        bolometric_insolation, flux_limit, hill_radius_km,
        orbit_averaged_insolation, stable_zone_km, to_host,
    };
    use crate::server::data::sql::execute_catalog_sql;

    fn fixture() -> DataFrame {
        df! {
            "pl_name" => &[
                "True b", "Msini b", "Small star b", "Close orbit b",
                "Eccentric b", "Too hot b", "Too cold b", "Small radius b",
                "Brown dwarf b", "Upper limit b", "Evolved host b",
            ],
            "hostname" => &[
                "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K",
            ],
            "default_flag" => &[1i64; 11],
            "st_teff" => &[
                5772.0, 5000.0, 5772.0, 5772.0, 5772.0, 5772.0, 5772.0,
                5772.0, 5772.0, 5772.0, 5772.0,
            ],
            "st_rad" => &[
                1.0, 0.8, 1.0, 0.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.8,
            ],
            "st_mass" => &[
                1.0, 0.8, 0.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
            ],
            "pl_orbsmax" => &[
                Some(1.0), Some(0.8), Some(1.0), Some(0.5), Some(1.0),
                Some(0.6), Some(2.1), Some(1.0), Some(1.0), Some(1.0),
                Some(1.0),
            ],
            "pl_orbper" => &[365.25; 11],
            "pl_orbeccen" => &[
                Some(0.0), Some(0.2), Some(0.0), Some(0.0), Some(0.6),
                Some(0.0), None, Some(0.0), Some(0.0), Some(0.0),
                Some(0.0),
            ],
            "pl_rade" => &[
                Some(10.0), None, Some(10.0), Some(10.0), Some(10.0),
                Some(10.0), Some(10.0), Some(5.0), Some(10.0), Some(10.0),
                Some(10.0),
            ],
            "pl_bmasse" => &[
                Some(300.0), Some(100.0), Some(300.0), Some(300.0),
                Some(300.0), Some(300.0), Some(300.0), Some(300.0),
                Some(5000.0), Some(300.0), Some(300.0),
            ],
            "pl_bmassprov" => &[
                "Mass", "Msini", "Mass", "Mass", "Mass", "Mass", "Mass",
                "Mass", "Mass", "Mass", "Mass",
            ],
            "pl_bmasselim" => &[0i64, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0],
            "tran_flag" => &[1i64, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            "cb_flag" => &[1i64, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            // "True b" only has an age limit, so its host table age is used.
            "st_age" => &[
                Some(1.0), None, None, None, None, None, None, None, None,
                None, None,
            ],
            "st_agelim" => &[
                Some(-1i64), None, None, None, None, None, None, None, None,
                None, None,
            ],
            "sy_dist" => &[
                Some(100.0), None, Some(50.0), Some(60.0), Some(70.0),
                Some(80.0), Some(90.0), Some(40.0), Some(30.0), Some(20.0),
                Some(100.0),
            ],
            "rowupdate" => &["2026-01-01"; 11],
        }
        .unwrap()
    }

    async fn run_fixture() -> Vec<super::ExomoonHost> {
        let exoplanets = fixture();
        let hosts = df! {
            "hostname" => &["A", "A"],
            "st_age" => &[4.0, 6.0],
            "st_agelim" => &[0i64, 0],
        }
        .unwrap();
        let result = execute_catalog_sql(
            Arc::new(hosts),
            Arc::new(exoplanets),
            HOSTS_QUERY.to_owned(),
            100,
        )
        .await
        .unwrap();
        let rows: Vec<HostRow> = result
            .data
            .into_iter()
            .map(|row| serde_json::from_value(row).unwrap())
            .collect();
        rows.into_iter().filter_map(to_host).collect()
    }

    #[tokio::test]
    async fn exomoon_query_filters_giants_and_habitable_light() {
        let hosts = run_fixture().await;
        let names: Vec<_> = hosts.iter().map(|h| h.name.as_str()).collect();
        assert_eq!(names, ["Msini b", "True b"]);

        let msini = &hosts[0];
        assert!(msini.mass_is_minimum);
        assert!(!msini.circumbinary);
        assert_eq!(msini.age, None);
        assert_eq!(msini.distance, None);

        let true_mass = &hosts[1];
        assert!(!true_mass.mass_is_minimum);
        assert!(true_mass.circumbinary);
        assert_eq!(true_mass.age, Some(5.0));
        // Earth's light is too much for a 0.1 M⊕ body in the narrow zone.
        assert!(!true_mass.conservative_zone);
        assert_eq!(true_mass.distance, Some(100.0));
        let expected_hill = 1.0 * (300.0 * 3.003e-6 / 3.0_f64).cbrt() * 1.496e8;
        assert!(
            (true_mass.hill_radius_km - expected_hill).abs()
                <= expected_hill * 0.001
        );
        assert_eq!(true_mass.stable_zone_km, (0.40 * expected_hill).round());
    }

    #[tokio::test]
    async fn estimates_differ_on_light_age_and_mass() {
        let mut host = run_fixture().await.remove(0);
        host.conservative_zone = true;
        host.age = Some(3.0);
        host.planet_mass = 1000.0;
        assert!(host.passes_all(Estimate::Pessimistic));

        host.planet_mass = 999.0;
        assert!(!host.passes_all(Estimate::Pessimistic));
        assert!(host.passes_all(Estimate::Optimistic));

        host.age = None;
        assert!(!host.enough_time(Estimate::Pessimistic));
        assert!(host.passes_all(Estimate::Optimistic));
        host.age = Some(1.9);
        assert!(!host.passes_all(Estimate::Optimistic));

        host.age = Some(3.0);
        host.conservative_zone = false;
        assert!(!host.right_light(Estimate::Pessimistic));
        assert!(host.passes_all(Estimate::Optimistic));
        host.planet_mass = 499.0;
        assert!(!host.passes_all(Estimate::Optimistic));
    }

    #[tokio::test]
    async fn exomoon_counts_query_counts_giants_before_cuts() {
        let exoplanets = fixture();
        let hosts = df! { "hostname" => &["A"] }.unwrap();
        let result = execute_catalog_sql(
            Arc::new(hosts),
            Arc::new(exoplanets),
            COUNTS_QUERY.to_owned(),
            1,
        )
        .await
        .unwrap();
        let counts = &result.data[0];
        assert_eq!(counts["giants"].as_i64(), Some(8));
        assert_eq!(counts["data_updated"].as_str(), Some("2026-01-01"));
    }

    #[test]
    fn exomoon_flux_and_hill_helpers() {
        let flux = bolometric_insolation(1.0, 5772.0, 1.0);
        assert!((flux - 1.0).abs() < 1e-12);
        assert!(
            (orbit_averaged_insolation(1.0, 0.5) - 1.0 / 0.75_f64.sqrt()).abs()
                < 1e-12
        );
        assert_eq!(flux_limit(RECENT_VENUS, 5780.0), 1.776);
        // 0.32 - 0.05547 + 0.001526 + 0.002874 - 0.0005011 at 4780 K.
        assert!((flux_limit(EARLY_MARS, 4780.0) - 0.2684289).abs() < 1e-9);

        let hill = hill_radius_km(1.0, 0.0, 4132.0, 1.0);
        let expected = (4132.0 * 3.003e-6 / 3.0_f64).cbrt() * 1.496e8;
        assert!((hill - expected).abs() < 1e-6);
        assert!((stable_zone_km(hill) - 0.40 * hill).abs() < 1e-6);
        let eccentric_hill = hill_radius_km(1.0, 0.5, 4132.0, 1.0);
        assert!((eccentric_hill - 0.5 * hill).abs() < 1e-6);
    }
}
