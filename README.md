# Exodata

![Coverage](https://codecov.io/gh/oiwn/exodata/branch/main/graph/badge.svg)
![Rust](https://img.shields.io/badge/rust-stable-orange?logo=rust)
![Leptos](https://img.shields.io/badge/leptos-0.8-blue)
![Deploy](https://img.shields.io/badge/deploy-NixOS-blue?logo=nixos)

A web application for exploring the NASA Exoplanet Archive data. Browse stellar hosts and exoplanets through an interactive UI or query the data programmatically via REST API.

Live site: https://exodata.space/

Source: <https://github.com/oiwn/exodata>

![Exoplanets Catalog overview](screenshot.png)

Built with Rust using [Leptos](https://github.com/leptos-rs/leptos) for the frontend, [Axum](https://github.com/tokio-rs/axum) for the backend, and [Polars](https://pola.rs/) for data processing.

## Features

- **Interactive Web UI** - Browse and sort stellar hosts and exoplanets tables with customizable columns
- **REST API** - Paginated endpoints for stellarhosts and exoplanets with sorting and column selection
- **SQL Queries** - Execute SELECT queries directly against the dataset via API
- **Hosted MCP** - Read-only MCP endpoint for agent access to curated insights
- **Exoplanet News** - Weekly catalog updates, articles and an [Atom feed](https://exodata.space/news/feed.xml)
- **Swagger Documentation** - Interactive API docs at `/swagger-ui`
- **Schema Introspection** - Get column metadata including descriptions and units

## Quick Start

Install stable Rust with the `wasm32-unknown-unknown` target, Cargo Leptos, Tailwind CSS CLI, `just` and `curl`.

```bash
just download-data
just convert-raw-files
just verify-data
cargo leptos watch --split
```

Open your browser to `http://127.0.0.1:3000`. See [data setup](specs/data-management.md) and [testing](specs/testing.md) for more details.

## Documentation

| Topic | Description |
|-------|-------------|
| [REST API](docs/api.md) | Endpoints, query parameters, SQL queries, response formats |
| [MCP Server](docs/mcp.md) | Hosted agent endpoint, tool list, and per-client configuration |
| [CLI Tools](docs/cli.md) | `exodata` package and commands for catalog queries, downloads, and insights |
| [Testing](specs/testing.md) | Unit tests, Playwright e2e, code coverage |
| [Deployment](DEPLOY.md) | NixOS VPS, Cachix CI builds, and rollout commands |
| [Architecture](specs/overview.md) | System design and component overview |
