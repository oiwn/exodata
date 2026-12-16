# Exoplanet Detail Page

The route `/exoplanets/:pl_name` renders all matching source records together with a canonical summary, deterministic CSS visual, scale comparison, and provenance exports. Locale aliases reuse the same component.

## Implementation

The parent module is [exoplanet_detail.rs](../src/components/exoplanet_detail.rs). Its children are `page.rs`, `hero.rs`, `comparison.rs`, `summary.rs`, `records.rs`, and `format.rs`. Feature styles live in [exoplanet-detail.css](../style/components/exoplanet-detail.css), imported by `style/tailwind.css`. Follow the shared [styling convention](web-frontend.md#styling-with-tailwind-css).

The page renders a back link, hero, canonical summary, radius comparison, and provenance section. It loads through a lazy route and a Leptos resource. Loading uses the feature-specific view. A missing detail payload renders the shared branded 404; operational loading errors render the branded 500 without raw server error text. SSR sets the corresponding HTTP status; recovery links retain the current locale.

## Data Contract

Error pages render at the route root with their own background, container, and recovery navigation. The successful profile shell and profile back link do not wrap the error template.

Only successful detail payloads emit the record-specific title, one description, one canonical, and Dataset JSON-LD, using the returned catalog name. Pending views emit no fabricated record metadata; 404/500 pages use generic error title/noindex without a record canonical/description/schema. Canonical and Dataset URLs use the shared path-segment encoder, matching sitemaps; localized detail aliases retain English canonicals until translated.

`get_exoplanet_detail` returns `Result<Option<ExoplanetDetail>, ServerFnError>`: `None` means no matching records, and errors indicate operational failures. The shared detail type from [functions.rs](../src/server/functions.rs) is:

```rust
pub struct ExoplanetDetail {
    pub selected_record_index: Option<usize>,
    pub pl_name: String,
    pub canonical: ExoplanetCanonicalSummary,
    pub records: Vec<Value>,
    pub metadata: HashMap<String, ColumnMetadata>,
}
```

Exact planet-name matching returns all source rows. The canonical builder in [exoplanet_canonical.rs](../src/server/exoplanet_canonical.rs) reuses the host record-summary helpers.

| Canonical field | Source and summary |
| --- | --- |
| `hostname` | Stable `hostname` summary |
| `discovery_method` | Most frequent `discoverymethod` |
| `discovery_year` | Stable `disc_year` summary |
| `orbital_period` | Numeric `pl_orbper` |
| `semi_major_axis` | Numeric `pl_orbsmax` |
| `radius` | Numeric `pl_rade` |
| `mass` | Numeric `pl_bmasse`, falling back to `pl_masse` only if no usable best-mass summary exists |
| `density` | Numeric `pl_dens` |
| `equilibrium_temperature` | Numeric `pl_eqt` |

Shared `exo-core` selection chooses the unique `default_flag = 1` row. Missing or ambiguous defaults yield no adopted values. `selected_record_index` points into the unchanged raw `records` array. All primary numeric, stable, and categorical values come from this row, without medians or cross-row filling. The mass fallback to `pl_masse` is restricted to this same row. Numeric counts, distinct counts, ranges, and categorical alternatives describe all records. Missing selected fields produce no summary. Disagreement means distinct source values, not statistical significance. See [backend details](web-backend.md#detail-contracts) for shared summary contracts.

## Current Rendering

- **Hero:** name, host link, record count, discovery information, and selected radius/mass values from the canonical summary. Missing stats use placeholders.
- **Visual:** local CSS classes selected deterministically from selected radius and equilibrium temperature. Selection order is hot, giant, sub-neptune, cold, then temperate. It is a decorative classification, not a measured image.
- **Summary:** renders canonical numeric, stable, and categorical values with counts and disagreement context.
- **Comparison:** uses the canonical selected radius and compares linear radii with Earth (1) and Jupiter (11.2). Display diameters have a minimum size. No radius means no visible comparison section.
- **Highlights:** page-specific facts from `exo_core::highlights::HighlightIndex`, built once at startup from canonical (`default_flag = 1`) rows and stored in `ApiState`. Planet facts: rank in its system and catalog percentile for radius, mass, orbital period, and equilibrium temperature; discovery cohort (method and year); size class. Host facts: planet-count rank, distance and temperature percentiles. A fact is skipped when an input is missing; no rank for single-planet systems; ties use competition ranking. The server sends structured values (mirrored, wasm-safe types in `src/server/functions.rs`); sentences come from the `highlights.*` locale keys. Highlights sit alongside the host prose and do not replace it.
- **Value hints:** every summary value on planet and host pages is a `Hint` ([hint.rs](../src/components/hint.rs)). Hover or focus opens a card, click or tap pins it, Esc closes the top card, and cards nest. Before hydration the card text is still in the DOM (`data-hint-ready`).
  - **Value card:** every source row's value with errors, limit flags, a safe `http(s)` reference link and year, and the **selected row** with its reason (host: `HostStarSummary.selection`; planet: the `default_flag = 1` row).
  - **Distinct values (#61):** "N values • M distinct" opens the distinct values with counts and sources.
  - **Nested terms:** terms such as minimum mass or upper limit carry their own hint (column metadata or `hint.*` locale text) and link to `/learn/glossary` anchors where one exists.
  - **Qualifiers:** planet mass shows true mass vs minimum mass (`pl_bmassprov`) and upper/lower limit badges from the selected record.
  - **Row selection (#99):** `TOI-561 b` shows values from one consistent selected row; a regression test in `exoplanet_canonical.rs` covers it.
- **Indexing:** `/ja` and `/zh-CN` detail pages render `<meta name="robots" content="noindex">` until they are translated; English detail pages stay indexable. Host pages keep one `<h1>`: the generated prose title is demoted to `<h2>`.
- **Provenance:** summary metrics, references, and a source-record table. JSON exports return the full detail payload; CSV exports return matching source rows. Links use encoded names under the unprefixed detail route.

The current payload has no separate `identity`, `visual`, or `provenance` fields. Proposed extensions and changes to summary consumption live in [ideas.md](ideas.md#detail-page-follow-ups).

## Verification

Canonical-summary and formatting tests cover source selection, missing fields, mass fallback, classification, and scaling. Shared export tests cover serialization and filenames; browser smoke tests cover mobile provenance containment. See [testing.md](testing.md) and the [checks skill](../.agents/skills/exodata-checks/SKILL.md).
