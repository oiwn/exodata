use std::cmp::Ordering;
use std::collections::HashMap;

use leptos::prelude::*;
use leptos::serde_json::{Map, Value};

use crate::server::functions::TableData;
use crate::server::functions::earth_like_planets::EarthLikePlanet;
use crate::table::Table;

const PAGE_SIZE: usize = 25;

const PLANET_COLUMN: &str = "Planet";
const HOST_STAR_COLUMN: &str = "Host";
const TEMPERATURE_COLUMN: &str = "Star (K)";
const INSOLATION_COLUMN: &str = "Light (× ⊕)";
const PLANET_RADIUS_COLUMN: &str = "R (R⊕)";
const PLANET_MASS_COLUMN: &str = "M (M⊕)";
const DENSITY_COLUMN: &str = "ρ (g/cm³)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SortColumn {
    Planet,
    HostStar,
    Temperature,
    Insolation,
    PlanetRadius,
    PlanetMass,
    Density,
}

impl SortColumn {
    fn label(self) -> &'static str {
        match self {
            Self::Planet => PLANET_COLUMN,
            Self::HostStar => HOST_STAR_COLUMN,
            Self::Temperature => TEMPERATURE_COLUMN,
            Self::Insolation => INSOLATION_COLUMN,
            Self::PlanetRadius => PLANET_RADIUS_COLUMN,
            Self::PlanetMass => PLANET_MASS_COLUMN,
            Self::Density => DENSITY_COLUMN,
        }
    }

    fn from_label(label: &str) -> Option<Self> {
        SORTABLE_COLUMNS
            .into_iter()
            .find(|column| column.label() == label)
    }
}

const SORTABLE_COLUMNS: [SortColumn; 7] = [
    SortColumn::Planet,
    SortColumn::HostStar,
    SortColumn::Temperature,
    SortColumn::Insolation,
    SortColumn::PlanetRadius,
    SortColumn::PlanetMass,
    SortColumn::Density,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SortDirection {
    Ascending,
    Descending,
}

impl SortDirection {
    fn toggled(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }

    fn query_value(self) -> &'static str {
        match self {
            Self::Ascending => "asc",
            Self::Descending => "desc",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SortState {
    column: SortColumn,
    direction: SortDirection,
}

impl Default for SortState {
    fn default() -> Self {
        Self {
            column: SortColumn::Insolation,
            direction: SortDirection::Ascending,
        }
    }
}

#[component]
pub fn EarthLikeResultsTable(
    rows: Signal<Vec<EarthLikePlanet>>,
) -> impl IntoView {
    let sort = RwSignal::new(SortState::default());
    let page = RwSignal::new(1_usize);
    // A new filter or sort starts again from the first page.
    Effect::watch(
        move || (rows.track(), sort.track()),
        move |_, _, _| page.set(1),
        false,
    );
    let sorted_rows = Memo::new(move |_| {
        let state = sort.get();
        let mut sorted = rows.get();
        sorted.sort_by(|left, right| compare_planets(left, right, state));
        sorted
    });
    let total_pages =
        Memo::new(move |_| sorted_rows.with(Vec::len).div_ceil(PAGE_SIZE).max(1));
    let on_sort = Callback::new(move |column: String| {
        if let Some(column) = SortColumn::from_label(&column) {
            toggle_sort(sort, column);
        }
    });

    view! {
        {move || {
            let total = sorted_rows.with(Vec::len);
            if total == 0 {
                return view! {
                    <p class="insight-data-panel__empty">
                        "No planets match the current filters."
                    </p>
                }
                .into_any();
            }

            let state = sort.get();
            let current = page.get().min(total_pages.get());
            let start = (current - 1) * PAGE_SIZE;
            let end = (start + PAGE_SIZE).min(total);
            let data = table_data(
                sorted_rows.with(|rows| rows[start..end].to_vec()),
            );
            view! {
                <div class="w-full min-w-0 max-w-full">
                    <Table
                        data=data
                        on_sort=on_sort
                        current_sort_column=Some(state.column.label().to_string())
                        current_sort_order=state.direction.query_value().to_string()
                        column_metadata=HashMap::new()
                        column_links=column_links()
                    />
                </div>
                <nav class="earth-like-pager" aria-label="Table pages" hidden={total_pages.get() <= 1}>
                    <span class="earth-like-pager__range">
                        {format!("Rows {}–{} of {}", start + 1, end, total)}
                    </span>
                    <div class="earth-like-pager__buttons">
                        <button
                            type="button"
                            class="earth-like-filter"
                            disabled={current <= 1}
                            on:click=move |_| page.update(|page| *page = page.saturating_sub(1).max(1))
                        >
                            "← Previous"
                        </button>
                        <span class="earth-like-pager__page">
                            {format!("Page {current} of {}", total_pages.get())}
                        </span>
                        <button
                            type="button"
                            class="earth-like-filter"
                            disabled={current >= total_pages.get()}
                            on:click=move |_| page.update(|page| *page += 1)
                        >
                            "Next →"
                        </button>
                    </div>
                </nav>
            }
            .into_any()
        }}
    }
}

fn table_data(planets: Vec<EarthLikePlanet>) -> TableData {
    let columns = SORTABLE_COLUMNS
        .into_iter()
        .map(|column| column.label().to_string())
        .collect::<Vec<_>>();
    let rows = planets
        .into_iter()
        .map(|planet| {
            let mut row = Map::new();
            row.insert(PLANET_COLUMN.to_string(), Value::String(planet.name));
            row.insert(
                HOST_STAR_COLUMN.to_string(),
                Value::String(planet.hostname),
            );
            row.insert(
                TEMPERATURE_COLUMN.to_string(),
                Value::from(planet.temperature),
            );
            row.insert(
                INSOLATION_COLUMN.to_string(),
                // Whole multiples of Earth's light; decimals add noise here.
                Value::from(planet.insolation.round() as i64),
            );
            row.insert(
                PLANET_RADIUS_COLUMN.to_string(),
                Value::from(planet.planet_radius),
            );
            row.insert(
                PLANET_MASS_COLUMN.to_string(),
                Value::from(planet.planet_mass),
            );
            row.insert(DENSITY_COLUMN.to_string(), Value::from(planet.density));
            Value::Object(row)
        })
        .collect::<Vec<_>>();
    let total = rows.len();
    TableData {
        rows,
        columns,
        total,
        total_all: total,
        page: 1,
        limit: total.max(1),
    }
}

fn column_links() -> HashMap<String, String> {
    HashMap::from([
        (PLANET_COLUMN.to_string(), "/exoplanets/".to_string()),
        (HOST_STAR_COLUMN.to_string(), "/stellarhosts/".to_string()),
    ])
}

fn toggle_sort(sort: RwSignal<SortState>, column: SortColumn) {
    sort.update(|state| {
        if state.column == column {
            state.direction = state.direction.toggled();
        } else {
            *state = SortState {
                column,
                direction: SortDirection::Ascending,
            };
        }
    });
}

fn compare_planets(
    left: &EarthLikePlanet,
    right: &EarthLikePlanet,
    state: SortState,
) -> Ordering {
    let number = |value: fn(&EarthLikePlanet) -> f64| {
        apply_direction(value(left).total_cmp(&value(right)), state.direction)
    };
    let primary = match state.column {
        SortColumn::Planet => {
            apply_direction(left.name.cmp(&right.name), state.direction)
        }
        SortColumn::HostStar => {
            apply_direction(left.hostname.cmp(&right.hostname), state.direction)
        }
        SortColumn::Temperature => number(|planet| planet.temperature),
        SortColumn::Insolation => number(|planet| planet.insolation),
        SortColumn::PlanetRadius => number(|planet| planet.planet_radius),
        SortColumn::PlanetMass => number(|planet| planet.planet_mass),
        SortColumn::Density => number(|planet| planet.density),
    };

    primary
        .then_with(|| left.name.cmp(&right.name))
        .then_with(|| left.hostname.cmp(&right.hostname))
}

fn apply_direction(ordering: Ordering, direction: SortDirection) -> Ordering {
    match direction {
        SortDirection::Ascending => ordering,
        SortDirection::Descending => ordering.reverse(),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        HOST_STAR_COLUMN, INSOLATION_COLUMN, PLANET_COLUMN, PLANET_RADIUS_COLUMN,
        SORTABLE_COLUMNS, SortColumn, SortDirection, SortState, column_links,
        compare_planets, table_data,
    };
    use crate::server::functions::earth_like_planets::EarthLikePlanet;
    use leptos::serde_json::Value;

    fn planet(name: &str, hostname: &str, radius: f64) -> EarthLikePlanet {
        EarthLikePlanet {
            name: name.to_string(),
            hostname: hostname.to_string(),
            temperature: 5800.0,
            stellar_radius: 1.0,
            orbital_separation: 1.0,
            insolation: 1.0,
            planet_radius: radius,
            planet_mass: 1.0,
            density: 5.5,
            filled: false,
        }
    }

    fn sorted_names(
        mut rows: Vec<EarthLikePlanet>,
        state: SortState,
    ) -> Vec<String> {
        rows.sort_by(|left, right| compare_planets(left, right, state));
        rows.into_iter().map(|planet| planet.name).collect()
    }

    #[test]
    fn radius_ascending_sort_has_deterministic_ties() {
        let state = SortState {
            column: SortColumn::PlanetRadius,
            direction: SortDirection::Ascending,
        };
        let rows = vec![
            planet("Tie B", "Host B", 1.0),
            planet("Large", "Host D", 3.0),
            planet("Tie A", "Host A", 1.0),
            planet("Small", "Host C", 0.5),
        ];

        assert_eq!(
            sorted_names(rows, state),
            vec!["Small", "Tie A", "Tie B", "Large"]
        );
    }

    #[test]
    fn default_sort_is_coolest_first() {
        let mut hot = planet("Hot", "Host A", 1.0);
        hot.insolation = 500.0;
        let mut warm = planet("Warm", "Host B", 1.0);
        warm.insolation = 100.0;

        assert_eq!(
            sorted_names(vec![hot, warm], SortState::default()),
            vec!["Warm", "Hot"]
        );
    }

    #[test]
    fn descending_radius_reverses_values_not_ties() {
        let state = SortState {
            column: SortColumn::PlanetRadius,
            direction: SortDirection::Descending,
        };
        let rows = vec![
            planet("Small", "Host C", 0.5),
            planet("Tie B", "Host B", 2.0),
            planet("Tie A", "Host A", 2.0),
        ];

        assert_eq!(sorted_names(rows, state), vec!["Tie A", "Tie B", "Small"]);
    }

    #[test]
    fn column_ties_break_by_name_then_host() {
        let by_host = SortState {
            column: SortColumn::HostStar,
            direction: SortDirection::Descending,
        };
        let rows = vec![
            planet("Beta", "Same", 1.0),
            planet("Alpha", "Same", 1.0),
            planet("Gamma", "Other", 1.0),
        ];

        assert_eq!(sorted_names(rows, by_host), vec!["Alpha", "Beta", "Gamma"]);
    }

    #[test]
    fn sort_labels_round_trip() {
        for column in SORTABLE_COLUMNS {
            assert_eq!(SortColumn::from_label(column.label()), Some(column));
        }
    }

    #[test]
    fn table_data_uses_friendly_keys_links_and_omits_flags() {
        let data = table_data(vec![planet("Test b", "Host A", 1.2)]);
        assert_eq!(data.columns.len(), SORTABLE_COLUMNS.len());
        let row = data.rows[0].as_object().expect("object row");
        assert_eq!(row.len(), SORTABLE_COLUMNS.len());
        assert_eq!(
            row.get(PLANET_COLUMN),
            Some(&Value::String("Test b".into()))
        );
        assert_eq!(row.get(PLANET_RADIUS_COLUMN), Some(&Value::from(1.2)));
        assert_eq!(row.get(INSOLATION_COLUMN), Some(&Value::from(1)));
        assert!(!row.contains_key("filled"));

        let links = column_links();
        assert_eq!(
            links.get(PLANET_COLUMN).map(String::as_str),
            Some("/exoplanets/")
        );
        assert_eq!(
            links.get(HOST_STAR_COLUMN).map(String::as_str),
            Some("/stellarhosts/")
        );
    }
}
