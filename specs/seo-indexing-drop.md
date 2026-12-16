# SEO: Indexing Drop (Oct–Nov 2026)

Investigation record and remediation plan for the loss of indexed pages reported in Google Search Console (GSC). Earlier baseline audit: [exodata_seo_audit.md](exodata_seo_audit.md). Related outage: [ferron-issue.md](ferron-issue.md).

## Observed (GSC, read 2026-12-02)

- Indexed pages: about 7.6K (stable through September), then 6.7K (Oct 17), 6.4K (Oct 19), 3.7K (Oct 23), 3.3K (Nov 9), 2.6K (Nov 14), and **538** (Nov 18 onward).
- Not indexed: **8,855**. Indexed plus not indexed stays about 9.4K, so URLs moved from indexed to not indexed. Few new URLs appeared.
- Dominant reason: **"Crawled – currently not indexed": 7,319** (~83% of not indexed). Validation: Not Started.

"Crawled – currently not indexed" means Google fetched the page successfully and chose not to index it. It is a quality/value decision, not a technical block.

## Ruled Out (live checks, 2026-12-01)

On a sample of 21 sitemap URLs (exoplanets, stellar hosts, home, insight):

- HTTP 200, 0.3–0.7 s through Cloudflare.
- Server-rendered `<title>`, meta description, exactly one `rel=canonical`. The canonical equals the sitemap `<loc>`.
- No `noindex` meta tag and no `X-Robots-Tag` header.
- `robots.txt` allows everything and references `sitemap-index.xml` (14 child sitemaps, 11,615 URLs: 19 static, 5,236 hosts, 6,360 exoplanets).
- Missing records and wrong-case or `+` URL variants return 404 with `noindex`.
- Host descriptions are deployed: 4,768 `description.md` files on the VPS.

## Findings

### F1. Exoplanet pages are thin templates (primary cause)

- 6,360 URLs (55% of the sitemap). About 270–500 visible words, with no page-specific sentences.
- The text is fixed labels with values filled in: "Stable across source rows", "N values • M distinct", "Values come from the archive's default parameter set…", "Selected source: …".
- Each page restates one NASA Exoplanet Archive record, which already exists on NASA's site.
- The stepped decline over several weeks is consistent with Google pruning low-value programmatic pages. It matches the dominant "Crawled – currently not indexed" reason.

### F2. Oct 8 canonical URL change (trigger for the Oct 17–23 drop)

- Commit `2a37963` ("seo improvements") changed `encode_path_segment` from `NON_ALPHANUMERIC` to `NON_ALPHANUMERIC` minus `-._~`. It also changed the sitemap encoding to match, and moved the detail-page canonical inside `<Suspense>` (still server-rendered).
- Effect: every detail canonical changed, for example `/exoplanets/XO%2D1%20b` became `/exoplanets/XO-1%20b`. Old forms still return **200** with a canonical pointing to the new form; they do not 301.
- Google had to drop the old indexed URLs and evaluate the new ones from scratch. Thin pages (F1) often fail that re-evaluation. The largest drop (6.4K to 3.7K) came about 2 weeks after this deploy.

### F3. Sitemap `lastmod` = deploy date (trigger for the Nov 14–18 drop)

- Every `<lastmod>` in the index and child sitemaps is `2026-11-10`, the VPS cutover and app start date. The value tracks process start or deploy, not data changes.
- Each restart marks all ~11.6K URLs as modified, which prompts a full re-crawl and re-evaluation. The drop from 2.6K to 538 came about a week after the Nov 10 migration.
- It also teaches Google that `lastmod` is unreliable for this site.

### F4. Locale detail pages: duplicate crawl space

- `/ja/...` and `/zh-CN/...` detail pages return 200. Their canonical points to the English URL and they have no hreflang. They are linked through the language switcher, and crawlers fetch them (Ferron access log).
- About 23K extra crawlable URLs. They use crawl budget and inflate the "not indexed" count (as "Alternate page with proper canonical tag"). They are not a direct cause of F1.

### F5. Minor

- Stellar host pages render two `<h1>` elements.
- Origin outage 2026-12-01 (Ferron file-descriptor exhaustion) plus a 4-minute burst on 2026-11-20. It postdates most of the drop and is not a cause. See [ferron-issue.md](ferron-issue.md).

### Prose

The generated stellar-host prose is not the cause. Host pages are the richest pages (300–1,000 words, with page-specific sentences). The gap is that exoplanet pages have **no** prose. The host prose is formulaic ("X is a star N light-years away…"). It is a secondary quality concern only; see [prose_harness.md](prose_harness.md).

## Remediation

| # | Change | Addresses | Priority |
|---|---|---|---|
| R1 | Exoplanet pages: either add page-specific content (generated planet summary, comparisons to host, siblings, and population; derived rankings) or `noindex` low-value planet pages and remove them from the sitemap, concentrating value on host pages that list their planets | F1 | Critical |
| R2 | Sitemap `<lastmod>`: emit the record's data update date (for example the archive `rowupdate` / `pl_pubdate` / `releasedate`); never use process start or deploy time; omit if unknown | F3 | High |
| R3 | 301 old over-encoded detail URLs (`%2D`, `%2E`, `%5F`, `%7E`) to the canonical `encode_path_segment` form | F2 | High |
| R4 | Locale detail pages: either `noindex` and keep out of crawlable links, or self-canonicalize plus reciprocal hreflang once translated | F4 | Medium |
| R5 | Single `<h1>` on host pages | F5 | Low |

Order: R2 and R3 are small and stop further churn, so do them first. R1 is the main recovery lever and needs a content decision.

**Status (2026-12-16, not yet deployed):**

- **R2, R3 done** in `pz6p`: data-based `lastmod`, 301 for over-encoded segments.
- **R1 done (first step)** in `itiy`: computed highlights on planet and host pages, alongside the host prose. **Decision pending** after reviewing real pages: replace the formulaic host prose, or add planet prose.
- **R4 done (noindex part)** in `itiy`: locale detail pages are `noindex`. The language switcher still links to them; making those links non-crawlable is open.
- **R5 done** in `itiy`.

## Verification

- R2: `curl /sitemap-exoplanets-1.xml` shows per-record dates that do not change across a service restart.
- R3: `curl -I /exoplanets/XO%2D1%20b` returns `301` with `Location: /exoplanets/XO-1%20b`.
- R4: a `/ja/exoplanets/...` response carries `noindex`, or self-canonical plus hreflang, as decided.
- GSC (leading indicators, weekly):
  - "Crawled – currently not indexed" stops growing.
  - Indexed count for host URLs recovers first.
  - After R1, start "Validate fix" for "Crawled – currently not indexed".

## Open Data Needs

- GSC sample URLs for "Crawled – currently not indexed": the split between planets and hosts, and between old `%2D` and new forms.
- Counts for the remaining not-indexed reasons (about 1,536 outside the dominant one).
