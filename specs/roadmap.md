# Roadmap

Committed follow-up work. Selected work is tracked in [ctx.md](ctx.md); uncommitted possibilities, including remaining SEO scope, live in [ideas.md](ideas.md).

## AI-native catalog

- [ ] Make the same catalog research usable by people and agents. Give each published Insight a canonical human-readable page, a reproducible query, source and measurement provenance, and structured metadata describing its result set.
- [ ] Define agent-facing Insight discovery and retrieval. Reuse the existing REST and MCP catalog surfaces for structured rows. Evaluate a Markdown representation for methodology, citations, query, and result summary that links back to the canonical HTML page.

## Prose Follow-up After Benchmark Acceptance

- [ ] B3: rig-core providers using variant labels: profile table, keys in `.env`, smaller-model comparisons, and manual promotion.
- [ ] Define the prose translation pipeline after pass-2 content lands.
- [ ] B5: deploy after content generation via `just nix-upload-descriptions`.

## Infrastructure Direction

- [x] Production runs on the prepaid Hostinger NixOS VPS. See [infrastructure.md](infrastructure.md) and [DEPLOY.md](../DEPLOY.md). Docker, Ansible, and OpenTofu were removed; removal of the retired droplet and leftover local state is handled by the maintainer. This supersedes the Ubuntu tarball/Ansible direction and the nginx part of the #43 issue-review item.

## Update tailwind

```
Command [tailwindcss] requested version v4.2.1, but a newer version v4.3.3 is available, you can try it out by setting the LEPTOS_TAILWIND_VERSION=v4.3.3 env var and re-running the command
```

## Shared Measurement Selection — Required Before Release

- [x] Define source-row selection: stellar hosts use the row with the most populated summary measurements; planets use the unique `default_flag = 1` row. No medians, nearest-median selection, or cross-row filling. See [detail contracts](web-backend.md#detail-contracts) for scoring and ties.
- [ ] Implement and verify shared selection for detail pages and exports, retaining raw records and a selected-record index for references, errors, and qualifiers. Confirm hero values, summary cards, and comparisons agree.
- [x] Reuse shared selection when implementing description-generation inputs.
- [ ] Present measurement qualifiers consistently: distinguish mass, minimum mass, and upper/lower bounds using the selected source record. This remains a separate pre-release requirement from selecting existing numeric values.

## Localized Route Declarations

- [ ] Define shared page routes once rather than repeating them for English, Simplified Chinese, and Japanese. Preserve existing URLs, parameters, query state, locale synchronization, lazy loading, SSR modes, 404 behavior, and the single app-wide `<main>`. Verify direct loads and client navigation across supported locales. Adding a locale should not require copying the route list.

## Separate Graphics Page

- [ ] Specify a dedicated page for graphical catalog exploration, distinct from homepage distribution bars (issue references #10 and #11). Define its content and interactions before choosing the rendering library.

^^^ no there must be separate page with graphics i think we'll use "rust-ui"
&&& Preserve the requirement for a separate graphics page. Homepage bars do not complete it; "rust-ui" remains a candidate until the page requirements and library choice are evaluated.

## Issue Review

- [ ] Review issues with the user one at a time against their current bodies, current code, and any necessary production evidence. Check GitHub state when that review is requested; do not reuse historical issue counts or closure recommendations as current facts.
- [ ] Clarify remaining acceptance criteria for harness integrations (#131, #133) and the CLI package description (#111), accounting for the existing OpenCode workflow and hosted MCP service.
- [ ] Investigate externally observed issues only with a reproduction: unexpected agent injection (#97), production caching/render delays (#87), and disputed dataset interpretations (#72, #90).
- [ ] Evaluate the infrastructure alternative raised in #43 as a separate research task, not as an assumed defect in the deployed proxy.

Issue numbers identify prior requests, not verified current open/closed status. Remaining concrete product and maintenance ideas are grouped in [ideas.md](ideas.md). Do not comment on, edit, or close GitHub issues without the user's authorization.
