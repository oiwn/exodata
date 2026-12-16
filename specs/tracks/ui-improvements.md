# Track: ui improvements

## Goal

Make the website look like a **precise science instrument**: dark, data-dense, and quietly animated. **Keep the exodata palette.** From [ergoscan.me](https://ergoscan.me), borrow the motion and data-presentation *techniques*, not its cartoonish style (mascots, bouncing characters, playful empty states). Give the homepage **real descriptive text** about the project and how data is served.

## State

- **Homepage** (`src/components/overview.rs`):
  - `bg-gradient-to-br from-slate-900 via-purple-900 to-slate-900` with a 40 px SVG grid at 20% opacity. All of it is inline Tailwind utility stacks, not yet semantic classes.
  - The `<h1>` has an emoji, a blue → purple → pink gradient, and Tailwind `animate-pulse` on the whole title.
  - Stats cards, then `HomepageManual`.
- **Styles:** Tailwind v4 (`style/tailwind.css`, empty `@theme`) plus per-page semantic CSS in `style/components/`.
  - **Palette in use** (by frequency): surfaces `slate-950/900/800`, borders `slate-700/800/600`, text `slate-100…500` and `gray-300`, accents `sky-200/300/500` and `cyan-200/300`, secondary `purple-300/400/500` and `purple-900`, positive `emerald-300`.
  - No shared design tokens.
  - **Fonts:** none defined. `style/main.scss` (`font-family: sans-serif`) is not built (`style-file` is commented out in `Cargo.toml`), so pages use Tailwind's default `ui-sans-serif, system-ui, …` and `ui-monospace, SFMono-Regular, Menlo, …` stacks.
  - Only one keyframe animation (`hydration-spin`).
- **Homepage text:** hero and stats only. No section says what the project is, where the data comes from, how it is refreshed, or that it is served over web, REST, MCP, and CLI.

## Decisions

- **Palette: keep exodata's.** Turn the colors already in use (see State) into tokens. Do not copy ergoscan's colors.
- **Borrow from ergoscan (techniques only):**
  - Hairline panel borders and consistent card radius.
  - A sans plus mono pairing, with `tabular-nums` on every number.
  - Stat tiles shaped as label, big value, unit or delta.
  - Short, purposeful motion: staggered tile entrance, live dot, breathing glow, a marquee tape.
- **Do not borrow:** mascots and character animations (`rent-miner-*`, `night-hop`, `empty-oops-*`), or playful copy.
- **Styling follows [web-frontend.md](../web-frontend.md#styling-with-tailwind-css):** move page and section utility stacks into **semantic classes** in `style/components/*.css` (for example `.home-hero`, `.home-hero__title`, `.stat-tile`). Keep only small one-off utilities inline.
- **Scan lines (homepage hero, at least):**
  - A static CRT line texture: `repeating-linear-gradient`, 1 px lines every 3 px, about 4% opacity.
  - One slow horizontal **sweep band** moving top to bottom (CSS `@keyframes` on `transform: translateY`, about 6–8 s, linear, infinite).
  - CSS only: no canvas, no JS.
- **Motion rules:** pure CSS, `transform`/`opacity` only (no layout thrash, no CLS). Everything is disabled under `prefers-reduced-motion: reduce`. Nothing blocks SSR content or hydration.
- **Front-page content ideas (from exovista.org):** candidates for the "Homepage project text" unit, each built from our own data.
  - **Detection methods breakdown:** counts and share per `discoverymethod` (transit, radial velocity, microlensing, imaging, other), each linking to a filtered `/exoplanets` view.
  - **Discovery timeline:** discoveries per `disc_year`, with a few milestone years marked by their actual planets (for example `51 Peg b`).
  - **Size classes:** counts of planets by radius bands (Earth-size, super-Earth, sub-Neptune, giant), as already used in planet summaries.
  - **Notable worlds:** a small set of cards linking to detail pages. Pick them through existing insights (nearest, largest, most planets) instead of hand-written claims.
  - **Catalog entry:** "browse the full catalog, no account required", linking to `/exoplanets` and `/stellarhosts`.
- **Content rules:**
  - Counts come from live data with the data **refresh date** shown.
  - No implied NASA endorsement; add a plain "independent, not affiliated with NASA; data from the NASA Exoplanet Archive" line.
  - Descriptive headings (searchable), not poetic taglines.
  - No gated content.
  - Every stated fact must be derivable from the catalog.
- **Fonts: IBM Plex Sans + IBM Plex Mono from the Google Fonts CDN.** Plex is open-licensed, designed for technical data, and fits the instrument look.
  - Load it with `<link rel="preconnect">` to `fonts.googleapis.com` and `fonts.gstatic.com`, plus one stylesheet link with `display=swap`. Limit it to the weights used (sans 400/500/600, mono 400/500).
  - Keep the system stacks as fallbacks in the `@theme` font tokens, so text renders immediately and the CDN font swaps in.
  - **Why the CDN:** simplest setup with no font files in the repo. The tradeoffs (a third-party connection, visitor IPs sent to Google) are accepted.

^^^ add idea about paralax + moving subtle voronoi polygons with slowly avoilved shapes (ideas? like in blender noise texture)
&&& Covered by draft task `5hsj` (`fancy-backdrop-effects`): a tiled voronoi SVG with a radial mask and a slow opacity pulse, plus CSS scroll parallax (`animation-timeline: scroll(root)`), with each layer moving at its own speed. Cells that slowly change shape, like Blender noise, would need an animated `feTurbulence`/`feDisplacementMap` filter or a canvas, which costs more GPU. I left them out and noted them as a possible follow-up.

## Units

### Design tokens and dark instrument theme

Goal: one shared token layer and font setup that every page uses, with no visual change to layout.

- [ ] Load IBM Plex Sans/Mono from the Google Fonts CDN in the app shell (`src/app.rs`): preconnect links plus one stylesheet link.
- [ ] Add tokens to the Tailwind `@theme` from the **existing exodata palette**: surface, panel, border, text, muted, accent (`sky`/`cyan`), secondary (`purple`), positive, radius, and ease.
- [ ] Add `--font-sans` / `--font-mono` tokens (Plex first, system stacks as fallback). Apply `tabular-nums` to numeric cells and stat values.
- [ ] Move the homepage hero and stat-card utility stacks into semantic classes (`.home-hero…`, `.stat-tile…`) using the tokens, with no visual change.

- Pages must keep their current structure; this unit changes only tokens and global type.
- Check the LCP/CLS impact of the CDN fonts; `display=swap` plus fallbacks should keep text visible immediately.

### Homepage hero: scan lines and sweep

Goal: an animated hero in the instrument style: line texture, a moving sweep band, a glowing accent rule, and live counters (planets, hosts, last data refresh).

- CSS-only overlay (`::before` texture, `::after` sweep). Respects reduced motion.
- Counters stay server-rendered numbers; an optional count-up animates only after hydration.

### Homepage project text

Goal: real copy below the hero, in English first, then `zh-CN` and `ja`. Sections:

1. **What Exodata is:** an open catalog of confirmed exoplanets and their host stars.
2. **Where the data comes from:** the NASA Exoplanet Archive `ps` and `stellarhosts` tables, the refresh date, and how the default parameter set and ranges across rows are shown.
3. **How we serve it:** the website, REST API, MCP server (`mcp.exodata.space`), CLI, and JSON/CSV exports, each with a link to its docs.
4. **Independence and attribution** (not affiliated with NASA), and how to cite the data.

- Text is SSR, translated through `locales/*.json`, and adds unique homepage content (supports [seo-indexing-drop.md](../seo-indexing-drop.md)).

### Data motion: entrance and discovery tape

Goal: staggered entrance for stat tiles and table rows, a live "data synced" dot, and a slow marquee of the most recently updated planets (from `rowupdate`) linking to their pages.

### Tables and detail pages restyle

Goal: apply the tokens to catalog tables and detail pages.

- Mono tabular numbers and hairline rows.
- KPI tiles in the ergoscan stat-card shape: label, big value, unit or delta.
- Keep the existing scale-comparison visual and restyle it.

## Acceptance

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo leptos build --split`
- [ ] `cargo lx --locked -- -D warnings`
- [ ] `cargo test --locked --workspace --all-features`
- [ ] `specdev check`

## Learned

- **ergoscan.me** is built with Next.js and Tailwind.
  - Its effects are plain CSS keyframes: `kpi-scale-up`, `hdr-drop`, `list-row-enter`, `price-tape` (`translate3d(-50%)`), `epoch-tape-breathe` (box-shadow glow), `cadence-live-dot`. It uses no canvas.
  - Fonts: Fira Sans/Code and IBM Plex Sans/Mono.
  - Scan lines do not appear in its CSS; they are our own addition.
  - Its cartoonish parts (mascot animations, playful copy) are what we leave out.
- **exovista.org:**
  - Useful patterns: a plain NASA-independence disclaimer, a per-method breakdown with counts, and a "no account required" catalog entry.
  - To avoid: mismatched, undated counts; NASA-logo testimonials; undefined "AI-driven" claims; poetic headings; stats that render as `0` without JS.

## Checkpoints
