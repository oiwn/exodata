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
    COALESCE(MAX(CASE WHEN default_flag = 1 THEN st_mass END), AVG(st_mass)) AS stellar_mass,
    COALESCE(
      MAX(CASE WHEN default_flag = 1 THEN pl_orbsmax END),
      AVG(pl_orbsmax),
      POWER(
        COALESCE(MAX(CASE WHEN default_flag = 1 THEN st_mass END), AVG(st_mass))
          * POWER(COALESCE(MAX(CASE WHEN default_flag = 1 THEN pl_orbper END), AVG(pl_orbper)) / 365.25, 2),
        1.0 / 3)) AS orbital_separation,
    COALESCE(MAX(CASE WHEN default_flag = 1 THEN pl_orbeccen END), AVG(pl_orbeccen), 0.0) AS eccentricity,
    COALESCE(
      MAX(CASE WHEN default_flag = 1 AND pl_rade > 0 THEN pl_rade END),
      AVG(CASE WHEN pl_rade > 0 THEN pl_rade END)) AS planet_radius,
    MAX(CASE WHEN default_flag = 1 AND pl_rade > 0 THEN pl_rade END) AS default_planet_radius,
    COALESCE(
      MAX(CASE WHEN default_flag = 1 AND pl_bmassprov = 'Mass' AND pl_bmasselim = 0 AND pl_bmasse > 0 THEN pl_bmasse END),
      AVG(CASE WHEN pl_bmassprov = 'Mass' AND pl_bmasselim = 0 AND pl_bmasse > 0 THEN pl_bmasse END)) AS planet_mass,
    COALESCE(
      MAX(CASE WHEN default_flag = 1 AND pl_bmassprov = 'Msini' AND pl_bmasselim = 0 AND pl_bmasse > 0 THEN pl_bmasse END),
      AVG(CASE WHEN pl_bmassprov = 'Msini' AND pl_bmasselim = 0 AND pl_bmasse > 0 THEN pl_bmasse END)) AS msini_mass,
    COALESCE(MAX(CASE WHEN default_flag = 1 THEN tran_flag END), MAX(tran_flag)) AS tran_flag,
    COALESCE(MAX(CASE WHEN default_flag = 1 THEN sy_dist END), AVG(sy_dist)) AS distance,
    MAX(NULLIF(rowupdate, 'null')) AS rowupdate
  FROM exoplanets
  GROUP BY pl_name
)"
    };
}

pub(crate) use filled_planets_cte;
