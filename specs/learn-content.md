# Learn Content

Science pages under `/learn`. They explain what exoplanets are, how they are found, and which stars host them, and they link into the catalog. Each page is **its own Rust file** so it can grow into rich content later.

## Pages and files

- **Registry:** [learn.rs](../src/components/learn.rs) holds `LearnPage` (slug, title, description, keywords, `LearnKind`, intro, `LearnSection`s, `LearnCount`, `LearnCatalog`), the `GLOSSARY` slice, path helpers, and the page components.
- **Methods:** `learn/methods/{transit,radial_velocity,microlensing,imaging,timing,astrometry}.rs`, one `PAGE` static each, listed in `learn/methods.rs`.
- **Spectral types:** `learn/stars/{o,b,a,f,g,k,m}.rs`, listed in `learn/stars.rs`.
- **Worlds:** `learn/worlds.rs` renders the interesting-worlds cards.
- **Pictograms:** `learn/pictograms.rs` is one inline-SVG set (`viewBox 0 0 64 64`, stroke style, `currentColor`, `aria-hidden`), shared by the homepage and learn pages. It holds only the discovery-method icons, a star glyph, and the "Get the data" access icons; world cards use Unicode symbols and spectral types use gradient circles (`star_class_color`).
- **Styles:** [learn.css](../style/components/learn.css).

## Routes

- `/learn`, `/learn/methods`, `/learn/methods/:slug`, `/learn/stars`, `/learn/stars/:slug`, `/learn/worlds`, `/learn/glossary`, each also under `/zh-CN` and `/ja`.
- **Unknown slug:** the branded 404.
- **One `<h1>`** per page, with `<Title>` and meta description from the registry.

## Data rules

- **Live counts** come from `get_stats()` (`DataStats`), never from prose. A method page counts planets by `discoverymethod`; a star page counts hosts by spectral letter.
- **`DataStats.stellar_classes`** is the full ordered `O, B, A, F, G, K, M` list, zeros included.
- **Catalog links** open `/exoplanets` or `/stellarhosts` with a `filter` for the method or class.
- **Interesting worlds:** `DataStats.worlds` is computed once at startup (`src/server/functions.rs`, `WorldRule`). A rule is skipped when no row matches.
  - `PulsarTiming`: a planet discovered by Pulsar Timing.
  - `MostPlanets`: the host with the highest `sy_pnum`.
  - `Circumbinary`: a host with archive `cb_flag = 1` (planets orbit both stars), most planets first. `sy_snum > 1` alone only means a multi-star system.
  - `Nearest`: the system with the lowest `sy_dist`.
  - `Hottest`: the planet with the highest `pl_eqt`.
  - `Largest`: the planet with the largest `pl_rade`.

## Language and indexing

- **Prose is English.** `zh-CN` and `ja` translate titles and navigation (`learn` locale namespace).
- **`noindex`** on `zh-CN` and `ja` learn pages until the prose is translated.
- **Sitemap:** English learn URLs are in `build_static_urls` ([handlers.rs](../src/server/handlers.rs)).
