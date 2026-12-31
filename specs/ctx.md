# Current Task Context

**v0.5.1 is live** (`cefa006`; operator confirmed on 2026-12-22): news section with Atom feed, hashed `/pkg` assets, `exodata dev arxiv`, four weekly digests and refreshed `data/`. Playwright e2e requires operator approval ([testing.md](testing.md)).

Deployment follow-up: `px65` (guided deploy and DEPLOY.md review), `htrx` (agent data downloads) and `pwot` (browser toolkit) remain open. The merged worktree `../exodata-wt-itiy` awaits operator cleanup.

## Current handoff

- **v0.5.2 is ready to commit and deploy:** `/insights/earth-like-planets` (`rois`), `/insights/gas-giant-moons` (`uvsy`) and the homepage `null` date fix (`eaw5`, task still a draft). Markdown companion deferred ([roadmap.md](roadmap.md#ai-native-catalog)).
- When Alex asks for workers, prompt the existing Herdr panes through the repo orchestrator skill in this checkout. Use built-in subagents only if Alex explicitly requests them.

## Deployment status

- Live on the NixOS VPS (`ssh exodata-vps`): Ferron + LE certificates behind the Cloudflare proxy (Full strict). MCP is at `mcp.exodata.space` (`/mcp` returns 308). DO is still up.
- CI `nixos.yml` runs on `v*` tags or by hand and pushes to Cachix; it never deploys. Deploy: `just nix-deploy <rev>`. Data: `just nix-upload-data` / `nix-upload-descriptions`. Secrets: `just nix-push-secrets`.
- Step 7 is deployed: Alloy sends host metrics and journal logs to Grafana Cloud (no errors). The Ferron log has no IPs or query strings. MCP `mcp_tool_call` events are verified.
- Never evaluate with `path:.`. The agent must not read `*.env` files.

## Weekly news

- Rhythm and file rules: [news.md](news.md), "Weekly Series". Workers draft and research; the orchestrator checks claims against the sources; the operator approves every text.
- **Digests** for November 22 and December 6, 13 and 20 are approved and in `content/news/` (`losf`, `ju4w`). Local data contains 6,488 planets through December 17 and all 35 referenced planets.
- **Copy revisions await approval.** The three local December digests now distinguish HIP 88962 b, the first two Gaia DR4 additions, and the seven that followed. After operator upload with `just nix-upload-news`, submit the existing `sitemap-static.xml` in Google Search Console and request indexing for the five news URLs. Google had not indexed those URLs at the December 27 check.
- **Sunday workflow (`mlwn`):** the repo's `weekly-news` skill is registered and the December 14–20 replay found all 11 additions. No December 27 digest was due because the archive had no in-week additions.
- **Paper list** `content/news/drafts/arxiv-2026-12-23.md` (`yzcb`): nine papers picked by the operator; the text is not approved yet. On Tuesday, December 22 or later, run `exodata dev arxiv --from 2026-12-14 --to 2026-12-20` again, offer up to three papers submitted December 18-20, then publish on Wednesday.
- **Lessons for the skill (`mlwn`):** check the DOI, because an old journal paper can be new on arXiv; "preprint" only for papers not yet accepted; read the whole week's list, not search hits; `TOI` planets can have older candidate rows that hide them from a "new planets" query.

## Open decisions

- **Homepage `null` date (`eaw5`):** the fix is in the v0.5.2 worktree and works on local data; the task still needs approval to close.
- **Where to start (`gabv`):** the outline and video list in `tmp/where-to-start-proposal.md` await approval.
- **About page (`6b7i`):** needs the contacts to show.
- **Multi-language content:** `/learn/start` (`gabv`) ships English first. Still to figure out: how long-form content (learn pages, videos, news) gets `zh-CN` and `ja` versions, who translates it, and when those pages become indexable. See [localization.md](localization.md).

## Next

1. Complete live checks for `ju4w` (`losf` done 2026-12-28; all four digests live, links verified). Reconcile `3ti5` (arXiv CLI) through specdev; its implementation and recorded acceptance checks are complete.
2. Grafana: the dashboard in `tmp/exodata-vps-dashboard.json` (v2 format, default data sources) has empty Ferron panels. Check the data source and the `{unit="ferron.service"}` lines. Add alerts and uptime checks.
3. Deployment handoff, DEPLOY.md review and the DigitalOcean shutdown decision.
