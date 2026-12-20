# Current Task Context

**v0.5.1 release preparation on `dev`**: news section with Atom feed, hashed `/pkg` assets, `exodata dev arxiv`, four weekly digests, refreshed `data/`. **v0.5.0 is live** (`2d87453`). Playwright e2e requires operator approval ([testing.md](testing.md)).

Deployment follow-up: `px65` (guided deploy and DEPLOY.md review), `htrx` (agent data downloads) and `pwot` (browser toolkit) remain open. The merged worktree `../exodata-wt-itiy` awaits operator cleanup.

## Deployment status

- Live on the NixOS VPS (`ssh exodata-vps`): Ferron + LE certificates behind the Cloudflare proxy (Full strict). MCP is at `mcp.exodata.space` (`/mcp` returns 308). DO is still up.
- CI `nixos.yml` runs on `v*` tags or by hand and pushes to Cachix; it never deploys. Deploy: `just nix-deploy <rev>`. Data: `just nix-upload-data` / `nix-upload-descriptions`. Secrets: `just nix-push-secrets`.
- Step 7 is deployed: Alloy sends host metrics and journal logs to Grafana Cloud (no errors). The Ferron log has no IPs or query strings. MCP `mcp_tool_call` events are verified.
- Never evaluate with `path:.`. The agent must not read `*.env` files.

## Hashed `/pkg` caching (#36, #87)

- `467c` awaits the release and live checks. Local e2e passed 9/9. Nix builds in CI. Check the affected browser without clearing its cache and confirm hashed `/pkg` responses are `immutable`.
- **Local trap:** never rebuild into a site folder that a running server is serving; the files then come from two builds. Preview builds use `CARGO_TARGET_DIR=$PWD/target/467c LEPTOS_SITE_ROOT=target/467c/site`.
- Later, optional: utoipa 6 / utoipa-swagger-ui 10 would remove the zip audit ignores.

## Weekly news

- Rhythm and file rules: [news.md](news.md), "Weekly Series". Workers draft and research; the orchestrator checks claims against the sources; the operator approves every text.
- **Digests** for November 22 and December 6, 13 and 20 are approved and in `content/news/` (`losf`, `ju4w`). Local data contains 6,488 planets through December 17 and all 35 referenced planets.
- **Paper list** `content/news/drafts/arxiv-2026-12-23.md` (`yzcb`): nine papers picked by the operator; the text is not approved yet. On Tuesday, December 22 or later, run `exodata dev arxiv --from 2026-12-14 --to 2026-12-20` again, offer up to three papers submitted December 18-20, then publish on Wednesday.
- **Lessons for the skill (`mlwn`):** check the DOI, because an old journal paper can be new on arXiv; "preprint" only for papers not yet accepted; read the whole week's list, not search hits; `TOI` planets can have older candidate rows that hide them from a "new planets" query.

## Open decisions

- **Homepage `null` date (`eaw5`):** small fix, not approved and not in v0.5.1.
- **Where to start (`gabv`):** the outline and video list in `tmp/where-to-start-proposal.md` await approval.
- **About page (`6b7i`):** needs the contacts to show.
- **Multi-language content:** `/learn/start` (`gabv`) ships English first. Still to figure out: how long-form content (learn pages, videos, news) gets `zh-CN` and `ja` versions, who translates it, and when those pages become indexable. See [localization.md](localization.md).

## Next

1. Commit and merge `dev` → `main`. Tag the merged commit `v0.5.1`, push the tag and wait for the Nix build. Deploy the tagged revision, upload data, then news. See [DEPLOY.md](../DEPLOY.md).
2. After the deploy, complete live checks for `467c`, `losf` and `ju4w`. Reconcile `3ti5` (arXiv CLI) through specdev; its implementation and recorded acceptance checks are complete.
3. Grafana: the dashboard in `tmp/exodata-vps-dashboard.json` (v2 format, default data sources) has empty Ferron panels. Check the data source and the `{unit="ferron.service"}` lines. Add alerts and uptime checks.
4. Deployment handoff, DEPLOY.md review and the DigitalOcean shutdown decision.
