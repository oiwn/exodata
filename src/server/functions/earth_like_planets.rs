use leptos::prelude::*;
use leptos::server_fn::ServerFnError;
use leptos::server_fn::codec::GetUrl;

#[cfg(feature = "ssr")]
use crate::server::{data::sql::execute_catalog_sql, handlers::ApiState};

/// One row per planet: the archive-default value of each field, filled from
/// the mean of the planet's other solutions when the default row lacks it.
/// A missing orbit is derived from the period and stellar mass (Kepler's
/// third law), matching how the composite table fills gaps.
macro_rules! filled_planets_cte {
    () => {
        "WITH filled AS (
  SELECT pl_name AS name, MAX(hostname) AS hostname,
    MAX(CASE WHEN default_flag = 1 THEN st_teff END) AS default_temperature,
    MAX(CASE WHEN default_flag = 1 THEN st_rad END) AS default_stellar_radius,
    MAX(CASE WHEN default_flag = 1 THEN pl_orbsmax END) AS default_orbit,
    COALESCE(MAX(CASE WHEN default_flag = 1 THEN st_teff END), AVG(st_teff)) AS temperature,
    COALESCE(MAX(CASE WHEN default_flag = 1 THEN st_rad END), AVG(st_rad)) AS stellar_radius,
    COALESCE(
      MAX(CASE WHEN default_flag = 1 THEN pl_orbsmax END),
      AVG(pl_orbsmax),
      POWER(
        COALESCE(MAX(CASE WHEN default_flag = 1 THEN st_mass END), AVG(st_mass))
          * POWER(COALESCE(MAX(CASE WHEN default_flag = 1 THEN pl_orbper END), AVG(pl_orbper)) / 365.25, 2),
        1.0 / 3)) AS orbital_separation,
    COALESCE(
      MAX(CASE WHEN default_flag = 1 AND pl_rade > 0 THEN pl_rade END),
      AVG(CASE WHEN pl_rade > 0 THEN pl_rade END)) AS planet_radius,
    MAX(CASE WHEN default_flag = 1 AND pl_rade > 0 THEN pl_rade END) AS default_planet_radius,
    COALESCE(
      MAX(CASE WHEN default_flag = 1 AND pl_bmassprov = 'Mass' AND pl_bmasselim = 0 AND pl_bmasse > 0 THEN pl_bmasse END),
      AVG(CASE WHEN pl_bmassprov = 'Mass' AND pl_bmasselim = 0 AND pl_bmasse > 0 THEN pl_bmasse END)) AS planet_mass,
    MAX(NULLIF(rowupdate, 'null')) AS rowupdate
  FROM exoplanets
  GROUP BY pl_name
),
measured AS (
  SELECT *,
    POWER(stellar_radius, 2) * POWER(temperature / 5772, 4)
      / POWER(orbital_separation, 2) AS insolation,
    5.51 * planet_mass / POWER(planet_radius, 3) AS density
  FROM filled
  WHERE temperature BETWEEN 5300 AND 6300
    AND stellar_radius > 0
    AND orbital_separation > 0
    AND planet_radius > 0
)
"
    };
}

/// Rocky Earth-sized planets around Sun-like stars. Mass must be a real
/// measurement (`pl_bmassprov = 'Mass'`, not an upper limit); density is
/// derived from mass and radius (Earth = 5.51 g/cm³).
pub const PLANETS_QUERY: &str = concat!(
    filled_planets_cte!(),
    "SELECT name, hostname, ROUND(temperature, 0) AS temperature,
       ROUND(stellar_radius, 3) AS stellar_radius,
       ROUND(orbital_separation, 4) AS orbital_separation,
       ROUND(insolation, 1) AS insolation,
       ROUND(planet_radius, 3) AS planet_radius,
       ROUND(planet_mass, 3) AS planet_mass,
       ROUND(density, 2) AS density,
       CASE WHEN default_temperature IS NULL OR default_stellar_radius IS NULL
            OR default_orbit IS NULL OR default_planet_radius IS NULL
            THEN 1 ELSE 0 END AS filled
FROM measured
WHERE planet_radius <= 1.6
  AND density BETWEEN 4 AND 8
ORDER BY insolation, name"
);

#[cfg(feature = "ssr")]
const COUNTS_QUERY: &str = concat!(
    filled_planets_cte!(),
    "SELECT COUNT(*) AS all,
       COUNT(CASE WHEN temperature BETWEEN 5300 AND 6300 THEN 1 END) AS sunlike,
       COUNT(CASE WHEN temperature BETWEEN 5300 AND 6300 AND stellar_radius > 0
                   AND orbital_separation > 0 AND planet_radius > 0
                   AND planet_radius <= 1.6 THEN 1 END) AS earth_sized,
       COUNT(CASE WHEN temperature BETWEEN 5300 AND 6300 AND stellar_radius > 0
                   AND orbital_separation > 0 AND planet_radius > 0
                   AND planet_radius <= 1.6 AND planet_mass > 0 THEN 1 END) AS with_mass,
       MAX(rowupdate) AS data_updated
FROM filled"
);

/// Insolation is stellar flux relative to Earth's:
/// (R/R☉)² (T/5772 K)⁴ / (a/AU)².
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct EarthLikePlanet {
    pub name: String,
    pub hostname: String,
    pub temperature: f64,
    pub stellar_radius: f64,
    pub orbital_separation: f64,
    pub insolation: f64,
    pub planet_radius: f64,
    pub planet_mass: f64,
    /// g/cm³, derived from mass and radius.
    pub density: f64,
    /// The default row lacked temperature, stellar radius, orbit or radius.
    pub filled: bool,
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct EarthLikePlanetsData {
    pub all: usize,
    pub sunlike: usize,
    /// Sun-like-host planets ≤ 1.6 R⊕ with stellar radius and orbit.
    pub earth_sized: usize,
    /// Of those, planets with a real measured mass.
    pub with_mass: usize,
    pub data_updated: Option<String>,
    pub planets: Vec<EarthLikePlanet>,
}

#[derive(serde::Deserialize)]
#[cfg(feature = "ssr")]
struct CatalogCounts {
    all: usize,
    sunlike: usize,
    earth_sized: usize,
    with_mass: usize,
    data_updated: Option<String>,
}

#[server(input = GetUrl)]
pub async fn get_earth_like_planets()
-> Result<EarthLikePlanetsData, ServerFnError> {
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
        query(PLANETS_QUERY, state.exoplanets_df.height()),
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
    let planets = matches
        .data
        .into_iter()
        .map(|mut row| {
            let flag = &mut row["filled"];
            *flag = serde_json::Value::Bool(flag.as_i64() == Some(1));
            serde_json::from_value(row)
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| -> ServerFnError {
            ServerFnError::ServerError(error.to_string())
        })?;

    Ok(EarthLikePlanetsData {
        all: counts.all,
        sunlike: counts.sunlike,
        earth_sized: counts.earth_sized,
        with_mass: counts.with_mass,
        data_updated: counts.data_updated,
        planets,
    })
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use std::sync::Arc;

    use polars::prelude::*;

    use super::PLANETS_QUERY;
    use crate::server::data::sql::execute_catalog_sql;

    #[tokio::test]
    async fn planets_query_keeps_only_rocky_earth_sized_with_real_mass() {
        // Each rejected row breaks exactly one criterion.
        let exoplanets = df! {
            "pl_name" => &["Rocky b", "Fluffy b", "Limit b", "Msini b", "Big b", "Cool b", "Filled b"],
            "hostname" => &["A", "B", "C", "D", "E", "F", "G"],
            "default_flag" => &[1i64, 1, 1, 1, 1, 1, 1],
            "st_teff" => &[5800.0, 5800.0, 5800.0, 5800.0, 5800.0, 4000.0, 5772.0],
            "st_rad" => &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
            "st_mass" => &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
            "pl_orbsmax" => &[Some(0.05), Some(0.05), Some(0.05), Some(0.05), Some(0.05), Some(0.05), None],
            "pl_orbper" => &[4.0, 4.0, 4.0, 4.0, 4.0, 4.0, 365.25],
            "pl_rade" => &[1.2, 1.5, 1.0, 1.0, 2.0, 1.0, 1.0],
            "pl_bmasse" => &[2.0, 1.0, 1.0, 1.0, 10.0, 1.0, 1.0],
            "pl_bmassprov" => &["Mass", "Mass", "Mass", "Msini", "Mass", "Mass", "Mass"],
            "pl_bmasselim" => &[0i64, 0, 1, 0, 0, 0, 0],
            "rowupdate" => &["2026-01-01"; 7],
        }
        .unwrap();
        let hosts = df! { "hostname" => &["A"] }.unwrap();

        let result = execute_catalog_sql(
            Arc::new(hosts),
            Arc::new(exoplanets),
            PLANETS_QUERY.to_owned(),
            100,
        )
        .await
        .unwrap();

        let names: Vec<_> = result
            .data
            .iter()
            .map(|row| row["name"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(names, ["Filled b", "Rocky b"]);
        let filled = &result.data[0];
        assert_eq!(filled["orbital_separation"].as_f64(), Some(1.0));
        assert_eq!(filled["filled"].as_i64(), Some(1));
    }
}
