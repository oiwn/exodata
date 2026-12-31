mod binary_systems;
mod common;
mod crowded_systems;
mod detail;
mod distant_exoplanets;
mod earth_like_planets;
mod earth_like_results;
mod equal_star_planet_pairs;
mod exomoon_hosts;
mod exomoon_papers;
mod exomoon_results;
mod hottest_stellar_hosts;
mod largest_exoplanets;
mod nearest_stellar_hosts;
mod overview;
mod planet_host_ratios;
mod registry;
mod smallest_exoplanets;

pub use detail::InsightDetailLazy;
pub use earth_like_planets::{EARTH_LIKE_PLANETS_PATH, EarthLikePlanetsLazy};
pub use exomoon_hosts::{EXOMOON_HOSTS_PATH, ExomoonHostsLazy};
pub use overview::InsightsLazy;
#[cfg(test)]
pub(crate) use {
    earth_like_planets::EarthLikePlanetsPage, exomoon_hosts::ExomoonHostsPage,
};
