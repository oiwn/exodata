# Web Frontend

The website uses Leptos SSR followed by WASM hydration. Route components, shared UI state, and semantic feature styles are maintained separately from server data processing.

## Shell, Routes, and Localization

[app.rs](../src/app.rs) provides metadata and locale contexts, the navbar, one app-wide `<main>`, route fallback, and footer. Its shell embeds the shared metadata JSON and hydration scripts. A pre-hydration overlay blocks interaction; [lib.rs](../src/lib.rs) removes it after hydration.

Current page routes are listed in [overview.md](overview.md#website). They use lazy components and `SsrMode::Async`. English routes are unprefixed; Simplified Chinese and Japanese aliases use `/zh-CN` and `/ja`. Route declarations currently repeat across locales while sharing page implementations.

The URL selects the locale. The language switcher preserves path, query, and fragment. REST, MCP, Swagger, sitemap, and JSON/CSV exports remain unprefixed. Global navigation and homepage content are translated; remaining page-specific strings and metadata are tracked in [localization.md](localization.md). Some table and detail links still use unprefixed paths; full locale retention during page navigation remains unfinished.

## Module Boundaries

- `components.rs` and `components/` expose lazy page features and shared UI.
- `table.rs` and `table/` own query state, navigation, pagination, column grouping, and rendering shared by the two catalog pages.
- `metadata.rs` owns the app-wide metadata store; `locale.rs` owns URL helpers.
- `metadata_helpers.rs` and `structured_data.rs` support page metadata, canonical URLs, encoded entity paths, and structured data.
- `server/functions.rs` defines shared serializable payloads. Its server function bodies execute on the server; payload types are not duplicated independently for SSR and hydration.

## Catalog Tables

`/stellarhosts` and `/exoplanets` have separate lazy page resources and dataset-specific defaults. They share `TableQueryState` transitions and `CatalogTableResult` rendering.

URL parameters are `page`, `sort`, `order`, `columns`, `filter`, and `exact`. **`exact=1`** switches the filter from substring match to trimmed, case-insensitive equality: on `/exoplanets` against `pl_name` **or** `hostname` (so `Kepler-55` returns all Kepler-55 planets), on `/stellarhosts` against `hostname`; `Kepler-55` never matches `Kepler-550`; a toggle next to the filter sets it.

**Layout:** the table has **no inner vertical scroll** and **no sticky header**; the page shows all its rows. Only horizontal overflow scrolls, and the first (name) column stays sticky with an opaque background. One toolbar row above the table holds pagination (left) and CSV / JSON / Copy link (right), wrapping on narrow screens; pagination also stays below the table. Edge shadows show when columns continue off-screen; rows have hairline separators. Numeric cells are right-aligned with `tabular-nums`, the unit sits in the header, and missing values show one muted marker with an accessible label. Headers are focusable and show the column description on hover or focus.

**Table tools:** reference columns (`pl_refname`, `disc_refname`, `st_refname`, `sy_refname`) render as links only when the archive anchor has an `http(s)` `href`, otherwise as plain text; raw HTML is never injected. Column presets set the visible columns through the same `columns` URL state. CSV and JSON buttons export the **current page** client-side. A copy-link button copies the current URL with all table state. Page defaults to 1 and is omitted from canonical query output at page 1. Sorting cycles ascending, descending, then cleared. Sorting, selected-column changes, and filter commits reset to page 1; pagination preserves other state. Removing a sort column clears the sort. Companion error/limit columns are excluded from the parsed display-column selection.

The exoplanets website defaults to `rowupdate` descending whenever no explicit sort is selected, including filtered, paginated, and custom-column URLs. Updated is included in its default display columns. Clearing an explicit sort restores the date default; the Updated header toggles between ascending and descending. Hiding Updated retains the descending default and shows a separate active-sort label. Navigation URLs preserve the effective sort, and reloads and browser history restore query state. Stellarhosts retains its existing sort cycle.

Default update-date ordering retains records with null update dates at the end and preserves source-row order within equal dates. Release dates are not substituted for update dates.

Invalid page values and pages beyond the filtered result range render the branded 404; zero matching rows still allow page 1. These website rules differ from backend page normalization; see [web-backend.md](web-backend.md#tables-and-schema).

The shared metadata store supplies header tooltips and the column selector, including after client navigation from the homepage. See [column-metadata.md](column-metadata.md). Column order controls currently use up/down buttons; drag-and-drop is not implemented.

The shared table accepts per-column detail-link routes. Exoplanet pl_name cells link to exoplanet profiles and hostname cells to stellarhost profiles; stellarhosts retains its existing hostname links. Destinations use the active locale and shared path-segment encoder, while displayed names remain unchanged. Null, empty, or whitespace-only names remain plain cells without detail links. The same mapping applies after sorting/filtering/pagination or custom column selection.

The exoplanet catalog opts into localized display headings for its eight default field keys, including when those keys appear in a custom selection. `Table` exposes an optional `exoplanet_headings` flag (default false); shared catalog rendering enables it only for the exoplanet surface. Other headings retain the existing formatter. Labels do not affect sorting/query keys, metadata descriptions/units, cell values, or stellarhost headings.

Catalog interface controls use locale resources, including page copy, column selection/reordering/counts, filter placeholders, pagination, and loading/error labels. Sorting, pagination, filtering, column changes, numeric page links, overview navigation, and object links preserve the active locale prefix while query field names remain unchanged. Headers and scalar cell text do not wrap; the existing horizontal scroll container accommodates wide tables. Header styling preserves scientific formula/identifier case instead of forcing uppercase.

Table cells use compact horizontal padding and header/filter cells have subtle separators. The eight default exoplanet headings provide localized explanatory hover/focus tooltips without a native show delay, retaining raw field identifiers and metadata unit strings; explicit caller descriptions take precedence. Other columns keep source metadata tooltips. Catalog titles have extra line-height/bottom room for gradient-text descenders, without changing the title or header font sizes.

The filter input aligns with the first column's left padding, uses normal-weight text, and has compact vertical padding. It remains bounded to 8rem and the available cell width; filtering events and query behavior are unchanged.

The English discovery headings are “Disc. year” and “Disc. method”. The mass heading is “Mass” (Chinese “质量”, Japanese “質量”); its tooltip retains the full mass-or-minimum-mass (M sin i) distinction, Earth-mass units, and pl_bmassprov reference. Discovery-method display cells abbreviate Radial Velocity as RV, Transit Timing Variations as TTV, Eclipse Timing Variations as ETV, Pulsation Timing Variations as PTV, Orbital Brightness Modulation as OBM, and Disk Kinematics as DK. Every abbreviated cell shows the full source name on immediate hover/focus; other method strings, source values, filtering, sorting, and exports keep their full text. Object names, dates, and numeric values retain their existing display formatting.

## Overview, Details, Insights, and Docs

**Shared `Hint` component** ([hint.rs](../src/components/hint.rs)): a `<button>` trigger with `aria-expanded` plus a non-modal card. Hover or focus opens it, click or tap pins it, a click outside closes unpinned cards, and Esc closes the innermost open card first. Card text is server-rendered and stays readable before hydration. Detail-page use is in [exoplanet-detail.md](exoplanet-detail.md).

The homepage h1 renders a shared decorative 🪐 span with normal text color outside the gradient text span. The three localized `home.hero_title` strings contain only title text; the icon is aria-hidden and does not inherit transparent gradient text styling.

The complete Stellar Systems and Exoplanets count cards are Leptos links to the locale-aware stellarhost/exoplanet tables, including their padding areas. They retain their visual styling and equal grid height and expose a visible keyboard focus ring. The average-temperature and average-distance cards remain informational.

`OverviewPage` fetches precomputed `DataStats` using `get_stats`. It renders summary cards and paired distribution blocks:

1. Planet classifications / orbital periods
2. Planet mass distribution / stellar classes
3. Discovery methods / discovery years
4. Planet temperature bands / detection sources

After the statistics, the homepage MCP section renders one localized heading, brief description, and locale-aware link to `/docs/mcp`. Setup commands and SQL examples live in the guide rather than on the homepage. The section uses locale JSON strings, an H2 beneath the catalog hero's H1, and stable fragment destinations `mcp-exoplanet-data`, `catalog-examples-title`, and `mcp-setup-title`; the latter two remain aliases into the brief introduction.

The MCP card has 1.5rem vertical padding, a 1.5rem gap after the statistics, and a 1.5rem gap before the footer. The statistics sections retain their existing 2.5rem spacing independently of the final MCP section.

Planet distributions count distinct planets using a canonical value per planet. The mass block uses median `pl_bmasse` values and fixed Earth-mass bands. The stellar-class block counts distinct hosts by the normalized leading letter of a canonical `st_spectype` value and displays the five most common classes. Its standard O/B/A/F/G/K/M row labels use localized conventional names such as yellow dwarf, orange dwarf, and red dwarf. These are class-level shorthand: because aggregation ignores the luminosity-class suffix, a row can also include giants of the same spectral class. An unrecognized leading letter remains unchanged. Planet-size categories, orbital-period units, temperature bands, and known discovery methods are also localized in the presentation layer; numeric mass/year labels and proper facility names remain language-neutral. Unknown data-provided labels remain unchanged. All blocks use `StatSection`, which renders each category's count and percentage of the displayed distribution.

Host details render hero/star visual, generated prose description (when one exists for the hostname), canonical summary, comparison, related planet cards, and provenance. Host and related-planet data use separate resources; the description arrives through `get_host_description` and folds to nothing on absence or error, so systems without stored prose render normally. Their contracts are in [backend details](web-backend.md#detail-contracts).

The star visual's Approximate color badge uses black text for both lines over an opaque pale tint derived from the temperature palette (including its missing temperature fallback). Its contrast is independent of the underlying star or page background. The badge retains its existing position, shape, and wording.

The stellar radius comparison places both stars in one shared dark panel. Per-star alignment wrappers have no card background, border, or rounded frame; circle scaling and labels remain unchanged, with side-by-side desktop and stacked mobile placement.

Canonical Summary source labels/separators, plain reference values, and the no-usable-source-row message use explicit light slate text against the dark detail background. Reference anchors keep their existing light-blue link style and destinations; this presentation rule does not affect record selection.

Planet details render hero/visual, canonical summary, comparison, and provenance with JSON/CSV exports. See [exoplanet-detail.md](exoplanet-detail.md). Both detail pages currently render feature-specific resource errors rather than routing all missing entities through the branded 404.

Insight page components use the frontend registry, which is tested against shared insight metadata. Server execution uses the core insight registry.

The standalone English Insight `/insights/earth-like-planets` is linked from the hub and listed in the static sitemap. It builds one row per planet: each field takes the `default_flag = 1` value, falls back to the mean of the planet's other solutions, and a missing `pl_orbsmax` is derived from `pl_orbper` and `st_mass` (Kepler's third law). The counts query uses the same fill. Planet radius is never estimated from mass. The result is confirmed rocky Earth-sized planets: Sun-like host (`st_teff` 5,300–6,300 K) with positive stellar radius and orbit, planet radius ≤ 1.6 R⊕, a real mass (`pl_bmassprov = 'Mass'`, `pl_bmasselim = 0`, default value else mean of such solutions), and derived density `5.51 × M / R³` of 4–8 g/cm³. Each row also carries stellar flux `(R★/R☉)² (T★/5772)⁴ / a²` relative to Earth. The counts query reports the funnel: all, Sun-like, Earth-sized, with measured mass. Server fn `server::functions::earth_like_planets::get_earth_like_planets`; page `components::insights::earth_like_planets`, table `earth_like_results`, styles `style/components/earth-like-planets.css`. Four tiles describe the matches only: count, closest to Earth (log mass–radius distance), coolest, widest orbit. `components::charts::scatter::ScatterChart` is a generic static SVG scatter (axes linear or log, Earth reference point, optional x/y bands, reference curve, one callout with a chosen side); below 640 px its text is enlarged and callout and band notes are hidden. The page renders three specs: mass vs radius (log, centred on Earth, Earth-like composition curve R ≈ M^0.27, closest planet labelled); density vs flux (rocky band 4–8 g/cm³, empty Earth-like light zone 0.25–2×, coolest planet labelled); orbital distance vs host temperature (Sun-like band, Mercury–Mars band, Earth at 1 AU / 5,772 K). There are no size filters. The compact table shows planet, host, star temperature, light (whole numbers), radius, mass and density, sorts coolest first, and pages at 25 rows (pager hidden for one page). The page includes its SQL, catalog update date, the number of filled planets, and selection-step counts. General SVG charts live in the shared `components::charts` module.

The standalone English Insight `/insights/gas-giant-moons` is linked from the hub and listed in the static sitemap. It asks one question per section (light, Hill radius, time, moon mass) and gives a pessimistic and an optimistic count after each one that removes planets, then the remaining planets, tidal heating (text only, not in either count), a Galaxy-wide estimate, the disputed candidates, method and papers. Server fn `server::functions::exomoon_hosts::get_exomoon_hosts`; page `components::insights::exomoon_hosts`, table `exomoon_results`, papers `exomoon_papers`, styles `style/components/exomoon-hosts.css`. Planet fields use the same fill as Earth-like planets (`catalog_cte`).

- **Base selection (SQL):** radius ≥ 6 R⊕, or mass ≥ 30 M⊕ without a radius; mass (true, else M sin i) present and ≤ 4,132 M⊕; `st_mass` ≥ 0.6, `st_rad` < 1.5, orbit ≥ 0.6 AU, eccentricity ≤ 0.5 (missing = 0).
- **Light (Rust, `to_host`):** orbit-averaged flux within the Kopparapu et al. 2014 limits for the star's temperature. Optimistic: recent Venus to early Mars; planets outside it are not returned. Pessimistic: runaway greenhouse for 0.1 M⊕ to maximum greenhouse.
- **Age:** default `st_age`, else the mean of the planet's other solutions, else the mean in `stellarhosts`; only rows with `st_agelim = 0`. Both estimates need ≥ 2 Gyr; an unknown age passes only the optimistic one.
- **Mass:** ≥ 1,000 M⊕ (pessimistic) or ≥ 500 M⊕ (optimistic).
- **Stable zone:** 0.40 of the Hill radius at periastron. It is shown but removes no planets.
- **Galaxy estimate:** computed from the constants in `GALAXY_PESSIMISTIC` and `GALAXY_OPTIMISTIC`, not from the catalog; the page lists every assumption.

The table defaults to the pessimistic planets, heaviest first, and can switch to the optimistic planets or all returned planets. Planet names carry no markers because they are link targets; circumbinary planets (`cb_flag`) show 2 in the Suns column.

For Sun-like-star planet sizes, the page leads with the planet-size distribution and renders a sortable matching-planet table. Its canonical HTML URL identifies the page and its dataset in JSON-LD. The methodology includes the source comparison and reproducible catalog query.

Docs pages select compiled `docs/` Markdown through [registry.rs](../src/components/docs/registry.rs). Rendering in [render.rs](../src/components/docs/render.rs) rewrites known Markdown document links to website routes. The renderer is called by the page component, not by a dedicated server function. Unknown documentation slugs have a docs-specific not-found view. Specs are not published automatically.

The English `/docs/mcp` landing page has an exoplanet-specific title and description, hosted endpoint and quick setup, source/refresh and reference-row answers, schema-first SQL examples, tool limits, and named detail exports. Client commands use explicit transport and scope where applicable; documentation checks inspect CLI help or primary sources without modifying client configuration.

## Styling with Tailwind CSS

Tailwind CSS v4 uses `style/tailwind.css`; no JavaScript Tailwind config is required. Semantic feature styles live in `style/components/*.css` and are imported by that entrypoint.

- Move large or repeated page/section utility stacks into semantic classes.
- Use `@apply` for utilities and ordinary CSS for custom styling.
- Keep small one-off layout and text utilities inline when useful. **Rule:** an inline `class` with more than three utilities moves to a BEM-style class in the component's CSS file (one file per component, for example `navbar.css`, `footer.css`, `column-selector.css`, `error-page.css`, `loading-overlay.css`).
- Classes are global: use feature-specific names such as `.host-hero`, `.host-hero__title`, `.host-provenance`, and `.planet-comparison`.
- Preserve the existing visual design during cleanup and limit changes to the component being worked on.

Existing examples are [stellarhost-detail.css](../style/components/stellarhost-detail.css) and [exoplanet-detail.css](../style/components/exoplanet-detail.css).

### Backdrop and effects

[backdrop.css](../style/components/backdrop.css) owns the site background and the decorative effects.

- **Base:** the `html` gradient is the only page background. **Page wrappers must stay transparent**, or they hide the backdrop.
- **Backdrop:** `Backdrop` in `src/app.rs` renders a fixed, `aria-hidden` `.backdrop` at `z-index: -1` on every page. It has three layers: a grid, a masked voronoi texture, and grain. The textures are `public/textures/*.svg`.
- **Homepage hero:** a CSS 3D orbit figure driven by `@property` angles, a badge, a glitch/glow title (`data-text`), a typewriter line with an `sr-only` copy, and a faint stream of `label=count` catalog tokens.
- **Tokens and fonts:** `@theme` in `style/tailwind.css` holds the palette tokens (`--color-surface`, `--color-panel`, `--color-border`, `--color-text`, `--color-muted`, `--color-accent*`, `--color-secondary*`, `--color-positive`), `--radius-card`, `--ease-instrument`, and `--font-sans` / `--font-mono` (IBM Plex from the Google Fonts CDN, system stacks as fallback). New styles use tokens, not raw hex.
- **Homepage science blocks:** below the hero, six **full-width** blocks: what exoplanets are, discovery methods, spectral types, interesting worlds, glossary, and getting the data. **Rule:** each block has an `h2`, at most one paragraph, and a "More" link to its `/learn` (or `/docs`) page; **at most one small pictogram per card**, and cards in a row have equal heights. "What are exoplanets" uses bullet facts without pictograms; discovery-method cards are compact rows with a 36 px pictogram left of the title and count; spectral types use a radial-gradient color circle and hide classes with zero hosts; interesting worlds are horizontal cards with a Unicode symbol on the left. The homepage stellar-classes distribution card shows the five largest classes in O→M order, so it matches the five mass bands. Content and data rules are in [learn-content.md](learn-content.md).
- **Homepage:** [homepage.css](../style/components/homepage.css) owns the science blocks, staggered stat tiles, and the recently-updated-planets tape (`DataStats.recent_planets`, duplicated once for a seamless loop, copy `aria-hidden`). The date shown is `DataStats.data_updated`, the newest `rowupdate` in the catalog.
- **Route progress:** `RouteProgress` in `src/app.rs` follows `Router`'s `set_is_routing` signal and shows a 2 px accent bar during client navigation.
- **Motion rules:**
  - Only `transform`, `opacity`, and registered custom properties are animated.
  - All motion sits under `prefers-reduced-motion: no-preference`.
  - Scroll parallax (`animation-timeline: scroll(root)`) and `.reveal` (`view()`) apply only under `@supports`. Without support, content stays visible.

## Build and Verification

Cargo Leptos builds the server with `ssr` and the client library with `hydrate`, disabling default features for both configured targets. Lazy routes require `--split`. The generated site is in `target/site`; deployment copies the entire site, including split WASM chunks.

See [testing.md](testing.md) for coverage and the [checks skill](../.agents/skills/exodata-checks/SKILL.md) for build, browser, and focused verification commands. Future frontend work remains in [ideas.md](ideas.md) and [roadmap.md](roadmap.md).
