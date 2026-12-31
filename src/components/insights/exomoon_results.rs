use std::cmp::Ordering;
use std::collections::HashMap;

use leptos::prelude::*;
use leptos::serde_json::{Map, Value};

use crate::server::functions::TableData;
use crate::server::functions::exomoon_hosts::{Estimate, ExomoonHost};
use crate::table::Table;

const PAGE_SIZE: usize = 25;
/// Typical mass of all moons together, as a share of the planet's mass.
const MOON_SYSTEM_SHARE: f64 = 1e-4;

/// Which planets the table shows; `None` is every planet.
type Filter = Option<Estimate>;

const FILTERS: [(Filter, &str); 3] = [
    (Some(Estimate::Pessimistic), "Pessimistic"),
    (Some(Estimate::Optimistic), "Optimistic"),
    (None, "All in the zone"),
];

fn matches_filter(filter: Filter, planet: &ExomoonHost) -> bool {
    filter.is_none_or(|estimate| planet.passes_all(estimate))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SortColumn {
    Planet,
    Insolation,
    Age,
    PlanetMass,
    MoonMass,
    StableZone,
    Suns,
    Distance,
}

impl SortColumn {
    fn label(self) -> &'static str {
        match self {
            Self::Planet => "Planet",
            Self::Insolation => "Light (× ⊕)",
            Self::Age => "Age (Gyr)",
            Self::PlanetMass => "Mass (M⊕)",
            Self::MoonMass => "Typical moons (M⊕)",
            Self::StableZone => "Stable zone (Mkm)",
            Self::Suns => "Suns",
            Self::Distance => "Dist (pc)",
        }
    }

    fn from_label(label: &str) -> Option<Self> {
        SORTABLE_COLUMNS
            .into_iter()
            .find(|column| column.label() == label)
    }
}

const SORTABLE_COLUMNS: [SortColumn; 8] = [
    SortColumn::Planet,
    SortColumn::Insolation,
    SortColumn::Age,
    SortColumn::PlanetMass,
    SortColumn::MoonMass,
    SortColumn::StableZone,
    SortColumn::Suns,
    SortColumn::Distance,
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
            column: SortColumn::PlanetMass,
            direction: SortDirection::Descending,
        }
    }
}

#[component]
pub fn ExomoonResultsTable(rows: Signal<Vec<ExomoonHost>>) -> impl IntoView {
    let sort = RwSignal::new(SortState::default());
    let filter = RwSignal::new(FILTERS[0].0);
    let page = RwSignal::new(1_usize);
    // A new filter or sort starts again from the first page.
    Effect::watch(
        move || (rows.track(), sort.track(), filter.track()),
        move |_, _, _| page.set(1),
        false,
    );
    let sorted_rows = Memo::new(move |_| {
        let state = sort.get();
        let selected = filter.get();
        let mut sorted = rows
            .get()
            .into_iter()
            .filter(|planet| matches_filter(selected, planet))
            .collect::<Vec<_>>();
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
        <div class="exomoon-filters" role="group" aria-label="Estimate">
            {FILTERS
                .into_iter()
                .map(|(option, label)| {
                    view! {
                        <button
                            type="button"
                            class="earth-like-filter"
                            aria-pressed=move || (filter.get() == option).to_string()
                            on:click=move |_| filter.set(option)
                        >
                            {label}
                        </button>
                    }
                })
                .collect_view()}
        </div>

        {move || {
            let total = sorted_rows.with(Vec::len);
            if total == 0 {
                return view! {
                    <p class="insight-data-panel__empty">
                        "No planets match this estimate."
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
                <p class="exomoon-note">
                    "Typical moons: 1/10,000 of the planet's mass, shared by all its moons. ≥ marks a minimum. Mkm is a million kilometres."
                </p>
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

fn cell(planet: &ExomoonHost, column: SortColumn) -> Value {
    // The moon mass and stable zone follow from the planet's mass.
    let minimum = if planet.mass_is_minimum { "≥" } else { "" };
    match column {
        SortColumn::Planet => Value::String(planet.name.clone()),
        SortColumn::Insolation => {
            Value::String(format!("{:.2}", planet.insolation))
        }
        SortColumn::Age => planet
            .age
            .map_or(Value::Null, |age| Value::String(format!("{age:.1}"))),
        SortColumn::PlanetMass => {
            Value::String(format!("{minimum}{:.0}", planet.planet_mass))
        }
        SortColumn::MoonMass => Value::String(format!(
            "{minimum}{:.2}",
            planet.planet_mass * MOON_SYSTEM_SHARE
        )),
        SortColumn::StableZone => Value::String(format!(
            "{minimum}{:.1}",
            planet.stable_zone_km / 1_000_000.0
        )),
        SortColumn::Suns => {
            Value::String(if planet.circumbinary { "2" } else { "1" }.to_string())
        }
        SortColumn::Distance => planet
            .distance
            .map_or(Value::Null, |pc| Value::String(format!("{pc:.0}"))),
    }
}

fn table_data(planets: Vec<ExomoonHost>) -> TableData {
    let rows = planets
        .iter()
        .map(|planet| {
            Value::Object(
                SORTABLE_COLUMNS
                    .into_iter()
                    .map(|column| {
                        (column.label().to_string(), cell(planet, column))
                    })
                    .collect::<Map<_, _>>(),
            )
        })
        .collect::<Vec<_>>();
    let total = rows.len();
    TableData {
        rows,
        columns: SORTABLE_COLUMNS
            .into_iter()
            .map(|column| column.label().to_string())
            .collect(),
        total,
        total_all: total,
        page: 1,
        limit: total.max(1),
    }
}

fn column_links() -> HashMap<String, String> {
    HashMap::from([(
        SortColumn::Planet.label().to_string(),
        "/exoplanets/".to_string(),
    )])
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
    left: &ExomoonHost,
    right: &ExomoonHost,
    state: SortState,
) -> Ordering {
    let number = |value: fn(&ExomoonHost) -> f64| {
        apply_direction(value(left).total_cmp(&value(right)), state.direction)
    };
    let primary = match state.column {
        SortColumn::Planet => {
            apply_direction(left.name.cmp(&right.name), state.direction)
        }
        SortColumn::Insolation => number(|planet| planet.insolation),
        SortColumn::Age => compare_optional(left.age, right.age, state.direction),
        SortColumn::PlanetMass | SortColumn::MoonMass => {
            number(|planet| planet.planet_mass)
        }
        SortColumn::StableZone => number(|planet| planet.stable_zone_km),
        SortColumn::Suns => apply_direction(
            left.circumbinary.cmp(&right.circumbinary),
            state.direction,
        ),
        SortColumn::Distance => {
            compare_optional(left.distance, right.distance, state.direction)
        }
    };

    primary.then_with(|| left.name.cmp(&right.name))
}

fn compare_optional(
    left: Option<f64>,
    right: Option<f64>,
    direction: SortDirection,
) -> Ordering {
    match (left, right) {
        (Some(left), Some(right)) => {
            apply_direction(left.total_cmp(&right), direction)
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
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
        FILTERS, SORTABLE_COLUMNS, SortColumn, SortState, compare_planets,
        matches_filter, table_data,
    };
    use crate::server::functions::exomoon_hosts::ExomoonHost;
    use leptos::serde_json::Value;

    fn planet(name: &str, planet_mass: f64) -> ExomoonHost {
        ExomoonHost {
            name: name.to_string(),
            hostname: "Host".to_string(),
            orbital_separation: 1.0,
            insolation: 0.8,
            conservative_zone: true,
            planet_mass,
            mass_is_minimum: false,
            age: Some(5.0),
            circumbinary: false,
            distance: Some(30.0),
            hill_radius_km: 12_000_000.0,
            stable_zone_km: 4_800_000.0,
        }
    }

    #[test]
    fn filters_go_from_strict_to_everything() {
        let planets = [
            planet("Heavy b", 1500.0),
            planet("Middle b", 600.0),
            planet("Light b", 100.0),
        ];
        let counts = FILTERS.map(|(filter, _)| {
            planets
                .iter()
                .filter(|planet| matches_filter(filter, planet))
                .count()
        });
        assert_eq!(counts, [1, 2, 3]);
    }

    #[test]
    fn rows_mark_minimum_masses_and_missing_values() {
        let mut minimum = planet("Kepler-16 b", 1500.0);
        minimum.mass_is_minimum = true;
        minimum.circumbinary = true;
        minimum.age = None;
        minimum.distance = None;
        let data = table_data(vec![minimum]);
        let row = data.rows[0].as_object().expect("object row");
        let text = |column: SortColumn| row[column.label()].as_str();

        // The name is also the link target, so it carries no extra marker.
        assert_eq!(text(SortColumn::Planet), Some("Kepler-16 b"));
        assert_eq!(text(SortColumn::PlanetMass), Some("≥1500"));
        assert_eq!(text(SortColumn::MoonMass), Some("≥0.15"));
        assert_eq!(text(SortColumn::StableZone), Some("≥4.8"));
        assert_eq!(text(SortColumn::Suns), Some("2"));
        assert_eq!(row[SortColumn::Age.label()], Value::Null);
        assert_eq!(row[SortColumn::Distance.label()], Value::Null);
    }

    #[test]
    fn default_sort_puts_heaviest_planet_first() {
        let mut rows = [planet("Light b", 100.0), planet("Heavy b", 1500.0)];
        rows.sort_by(|left, right| {
            compare_planets(left, right, SortState::default())
        });
        assert_eq!(rows[0].name, "Heavy b");
    }

    #[test]
    fn sort_labels_round_trip() {
        for column in SORTABLE_COLUMNS {
            assert_eq!(SortColumn::from_label(column.label()), Some(column));
        }
    }
}
