# Current Task Context

**v0.5:** `pz6p`, `b3qo`, `itiy`, `6nu2` done (uncommitted). **v0.5 batch:** `rmb7`, `hemp`, `mtxz`, `yqrf` done (uncommitted). `lhge` done. **v0.5 release:** first `nixos.yml` run failed (cargo-leptos built with nixpkgs rustc 1.95); fixed by building everything with Rust 1.100.1 (rust-overlay bump), uncommitted. `zmrd` (CI once per stage) and `vnhv` (Node 24 actions) in approval. The agent may not run Playwright e2e here; the operator runs it. `htrx` is still a draft. Then `px65` (guided v0.5 deploy, code first, `DEPLOY.md` check; depends on both), which also covers 0017 step 8's DEPLOY.md part. Draft `pwot` awaits approval. Worktree `../exodata-wt-itiy` is merged and can be removed.

Current focus: [0017-hostinger-nixos-deployment](tasks/0017-hostinger-nixos-deployment.md) (draft), steps 7–8. Decisions recorded in its steps 2–7.

## catchup

- Live on the NixOS VPS (`ssh exodata-vps`): Ferron + LE certificates behind the Cloudflare proxy (Full strict). MCP is at `mcp.exodata.space` (`/mcp` returns 308). DO is still up.
- CI `nixos.yml` runs on `v*` tags or by hand and pushes to Cachix; it never deploys. Deploy: `just nix-deploy <rev>`. Data: `just nix-upload-data` / `nix-upload-descriptions`. Secrets: `just nix-push-secrets`.
- Step 7 is deployed: Alloy sends host metrics and journal logs to Grafana Cloud (no errors). The Ferron log has no IPs or query strings. MCP `mcp_tool_call` events are verified.
- Never evaluate with `path:.`. The agent must not read `*.env` files.

## Hashed `/pkg` caching (#36, #87)

- `6p5k` (prewarm) is done. Hashing was dropped there: cargo-leptos 0.3.6 keeps the `__wasm_split.<hash>.js` name across builds, so a warm browser runs the old main JS against the new wasm and lazy routes break. Fixed upstream in cargo-leptos 0.3.13 (#658, #690).
- Done, not committed: `cargo update` (wasm-bindgen 0.2.130), `.cargo/audit.toml` ignores RUSTSEC-2026-0545 and -0548 (zip 3, build-only via utoipa-swagger-ui 9), and `infrastructure/nix/packages/exodata.nix` with wasm-bindgen-cli 0.2.130 and its own cargo-leptos 0.3.13. Local cargo-leptos is 0.3.13. Rust checks, e2e (9/9) and audit pass. The Nix package is first built by CI `nixos.yml`; never build it locally.
- Next: rerun `nix flake check` (evaluation only), then turn hashing back on:
  - Nix package: `LEPTOS_HASH_FILES = "true"` and install `target/release/hash.txt` to `$out/bin`; the Nix module gets the same flag at runtime.
  - `src/app.rs`: `HashedStylesheet id="leptos"` in `shell` instead of `Stylesheet`.
  - `immutable_pkg_middleware` in `handlers.rs`, layered in `main.rs` only when `hash_files` is on, plus its test.
  - `specs/web-backend.md`: the Static assets paragraph.
- Verify by repeating the check that failed: hashed release build A, then build B with a different `BUILD_TIMESTAMP`, both opened in one persistent Playwright profile. B must get a new loader name, client navigation to `/exoplanets` must work, and the console must show no errors. The setup scripts were in the session scratchpad, which may have been cleared.
- Later, optional: utoipa 6 / utoipa-swagger-ui 10 would remove the zip audit ignores.

## Next

1. User: PR `dev` → `main`, merge; then `git tag vX.Y.Z && git push origin vX.Y.Z` to confirm the tag-triggered build.
2. Grafana: the dashboard in `tmp/exodata-vps-dashboard.json` (v2 format, default data sources) has empty Ferron panels. Check the data source and the `{unit="ferron.service"}` lines. Add alerts and uptime checks.
3. Step 8: DEPLOY.md, handoff, and the DO shutdown decision.
