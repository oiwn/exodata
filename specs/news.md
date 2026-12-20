# News Section

News articles are Markdown files with TOML front matter, published at `/news` and `/news/:slug`. Articles are deployed by `rsync` without rebuilding the site.

## Article Format

Each article lives in `content/news/<slug>.md`. The slug is the file stem and must contain only lowercase ASCII letters, digits, and hyphens. Approved articles are committed under `content/news/`; work-in-progress articles live in `content/news/drafts/`, which is committed but never loaded or uploaded.

Front matter is TOML between `+++` lines, followed by the Markdown body:

```toml
+++
title = "Weekly catalog update"
date = "2026-12-20"
kind = "weekly"
summary = "One-sentence description shown in lists and metadata."
data_through = "2026-12-17"
planets = ["Kepler-22 b"]
sources = ["https://example.com/source"]
+++
```

- `title`, `date`, `kind`, and `summary` are required.
- `date` and optional `data_through` must be `YYYY-MM-DD` dates.
- `kind` is `weekly`, `arxiv`, or `community`.
- `planets` holds exact catalog planet names and `sources` holds source URLs; both default to empty.
- Markdown is rendered with the docs Markdown renderer. Markdown `<h1>` headings are demoted to `<h2>` so the page title is the only `<h1>`.

## Weekly Series

- Digest: `kind = "weekly"`, file `weekly-<Sunday>.md` (for example `weekly-2026-12-20.md`), covers Monday-Sunday, `date` is that Sunday, and `data_through` is the last catalog update inside the week; a week with no catalog additions has no digest.
- Paper list: `kind = "arxiv"`, file `arxiv-<Wednesday>.md`, covers the same Monday-Sunday, and `date` is the Wednesday after it; papers are chosen by arXiv submission date, taken from `exodata dev arxiv`.
- In both, `summary` starts with the date range, and the body includes the line `This digest covers Monday, ... to Sunday, ..., <year>.` or `This list covers ...`.
- The operator approves every text before it moves from `drafts/` to `content/news/`.

## Loading

At startup the SSR server reads `EXO_NEWS_DIR` (default `content/news`) once into the shared `ApiState`. Only top-level `.md` files are loaded; subdirectories such as `drafts/` are ignored. Invalid files and invalid slugs are logged and skipped. A missing directory yields no articles.

Articles are sorted newest first by `date`, then by `data_through` newest first (articles without it go last within the day), with slug as the tiebreaker. Editing the directory requires an app restart to take effect.

## Routes and Metadata

- `/news` lists articles with title, date, kind, and summary. `?kind=weekly|arxiv|community` filters the list; an unknown kind shows all articles. An empty result shows an empty state.
- `/news/:slug` renders the article, its metadata, sources, and links to `/exoplanets/:pl_name` for `planets`. An unknown slug renders the branded 404 page with status 404.
- `/news/feed.xml` serves an Atom feed built at startup (`application/atom+xml; charset=utf-8`). It has title, id, self link, alternate link to `/news`, author `Exodata`, and `updated` set to the newest article date (or `1970-01-01T00:00:00Z` when there are no articles). Entries follow `/news` order and carry title, id and absolute link from `site_url`, `updated` and `published` at the article date midnight UTC, and summary. All values are XML-escaped. The static route takes precedence over `/news/:slug`.
- News pages include `<link rel="alternate" type="application/atom+xml" href="/news/feed.xml" title="Exodata news">`; the `/news` header and each article page show an `RSS feed` button linking to `/news/feed.xml`, and the `/news` header also shows the note `Follow new articles in any feed reader.`
- `/zh-CN/news`, `/zh-CN/news/:slug`, `/ja/news`, and `/ja/news/:slug` render the same English content with `noindex` and the English `/news` URL as canonical.
- The sitemap includes `/news` (with `lastmod` set to the newest article date when articles exist) and each article with its article `date` as `lastmod`.

## Publishing

`content/news` is excluded from the Nix app source so a new article does not change the app build. The NixOS module creates `/var/lib/exodata/news` and sets `EXO_NEWS_DIR` to it.

`just nix-upload-news` syncs top-level articles from `content/news/` to the server with `rsync --delete` (excluding `drafts/`) and restarts `exodata`. It stops before syncing when `content/news/` has no `.md` files, so an empty local directory cannot delete live articles. Upload data with `just nix-upload-data` before publishing an article that links to newly added planets.
