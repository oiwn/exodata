# Deployment Guide

## Overview

Production runs on the NixOS VPS `exodata-vps` (public site: `https://exodata.space`).
The host and application are declared in `infrastructure/nix/` and built in GitHub
Actions by `.github/workflows/nixos.yml`, which pushes every built path to the
Cachix cache `exodata.cachix.org`. The VPS never compiles; deployment pulls
the CI-built closure over SSH with `nixos-rebuild`.

GitHub Actions never deploys. Deployment is always a manual `just nix-deploy <rev>`.

## Quick Reference

```bash
# Deploy a pushed, CI-built commit:
just nix-deploy $(git rev-parse HEAD)

# Return to the previous NixOS generation:
just nix-rollback

# Upload Parquet data and metadata TOML files, then restart the app:
just nix-upload-data

# Upload generated description.md files, then restart the app:
just nix-upload-descriptions

# Upload approved news articles (never drafts), then restart the app:
just nix-upload-news

# Push Grafana Alloy credentials to the VPS:
just nix-push-secrets
```

## Prerequisites

- SSH alias `exodata-vps` configured for root access (`ssh root@exodata-vps`).
- Nix installed locally with flakes enabled.
- `just` task runner installed (`brew install just`).
- `rsync` locally (and on the VPS) for data and description uploads.
- Cachix auth token stored as the `CACHIX_AUTH_TOKEN` repository secret so CI can
  push builds.

Evaluate the flake only through Git-backed refs (for example `.#exodata-vps`);
never use `path:.`, which copies Git-ignored credential files into the local Nix store.

## CI Policy

- Local prek hooks run on commit: gitleaks, typos, fmt, clippy and tests.
- A PR into `main` runs code-quality, tests, e2e, coverage, and deps-audit
  (deps-audit only when Cargo files change).
- Nothing runs on push to `main`.
- `nixos.yml` builds only on `v*` tags or a manual
  `gh workflow run nixos.yml --ref main`.
- deps-audit also runs weekly.

## Deploy a CI-Built Commit

After merging a release PR into `main`, fetch the merged revision and push the release tag (for example, `v0.5.1`):

```bash
git fetch origin
git tag -a v0.5.1 origin/main -m "Exodata v0.5.1"
git push origin refs/tags/v0.5.1
```

CI builds on `v*` tags. For an untagged commit, trigger the build manually:

```bash
gh workflow run nixos.yml --ref dev
```

Wait for the run to finish at <https://github.com/oiwn/exodata/actions>. It
evaluates the flake, builds the app and host, and pushes the results to Cachix.

Then deploy the exact built revision (use the corresponding tag for a tagged release):

```bash
just nix-deploy $(git rev-parse 'v0.5.1^{commit}')
```

The recipe switches to `github:oiwn/exodata/<rev>#exodata-vps`, pulling the
Cachix cache and restarting the `exodata` systemd service.

For a manually triggered build, pass the commit SHA shown in the successful workflow run to `just nix-deploy`.

## Rollback

```bash
just nix-rollback
```

This runs `nixos-rebuild switch --rollback` on the VPS and returns to the
previous NixOS generation.

## Upload Data, Descriptions and News

Data lives outside the Nix store, under `/var/lib/exodata/` on the VPS.

Upload Parquet and metadata TOML files from `data/`:

```bash
just nix-upload-data
```

Upload generated stellar-host descriptions (`description.md` only) from
`content/systems/`:

```bash
just nix-upload-descriptions
```

Upload approved news articles from `content/news/` (drafts are excluded):

```bash
just nix-upload-news
```

Each recipe restarts `exodata` after syncing, because the app loads data,
descriptions, and news at startup. `nix-upload-news` stops before syncing when
`content/news/` has no `.md` files, so `rsync --delete` cannot wipe live
articles. Upload data with `just nix-upload-data` before publishing an article
that links to newly added planets.

## Secrets

Runtime credentials are not kept in Git or the Nix store. For monitoring, copy
`infrastructure/nix/alloy.env.example` to `infrastructure/nix/alloy.env` (Git-ignored),
fill in the Grafana Cloud credentials, then push it:

```bash
just nix-push-secrets
```

This installs a root-only `/var/lib/secrets/alloy.env` on the VPS and restarts
`alloy`.

## Monitoring

Grafana Alloy runs as a systemd service on the VPS. It ships host metrics and
`exodata` journald logs to Grafana Cloud for dashboards and alerts.

## Troubleshooting

```bash
# SSH into the VPS:
ssh exodata-vps

# Service status:
ssh exodata-vps systemctl status exodata

# Recent logs:
ssh exodata-vps journalctl -u exodata -n 100 --no-pager

# Follow logs:
ssh exodata-vps journalctl -u exodata -f
```

- Service failing at startup: check that data exists in `/var/lib/exodata/data/`
  and descriptions in `/var/lib/exodata/content/`; re-run `just nix-upload-data`
  or `just nix-upload-descriptions`.
- Monitoring agent issues: `ssh exodata-vps systemctl status alloy` and
  `ssh exodata-vps journalctl -u alloy -n 100 --no-pager`; re-run
  `just nix-push-secrets` if credentials changed.
- CI build failure: check the GitHub Actions logs and confirm the Cachix token
  secret is still valid.
- Bad deployment: run `just nix-rollback`.
