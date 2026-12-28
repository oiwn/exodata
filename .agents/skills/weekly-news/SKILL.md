---
name: weekly-news
description: >-
  Research and draft Exodata's Sunday catalog update for operator approval.
  Use for weekly catalog digests, including historical replays and weeks
  without confirmed additions.
---

# Sunday catalog digest

Read [the news spec](../../../specs/news.md#weekly-series) and the
[Exodata data skill](../exodata-data/SKILL.md) from the repository root.

## Establish the week's additions

1. Set the inclusive Monday–Sunday coverage window. Read the prior digest's
   `data_through` and the last few headlines, summaries, and planet lists.
   If one or more weeks were skipped, use the prior digest to identify what
   readers have already seen. Keep this week's Monday boundary for additions.
2. Check [NASA Exoplanet Archive news](https://exoplanetarchive.ipac.caltech.edu/docs/exonews_archive.html)
   and the latest catalog data. Follow the data skill's refresh workflow if
   current inputs are stale and the refresh is authorized. For historical
   replays use the available snapshot and the archive notices for those dates.
   A stale local snapshot cannot establish an empty week.
3. Compare the prior and current confirmed catalogs when both snapshots are
   available. Use week-bounded `releasedate` and `rowupdate` queries for leads,
   then reconcile with the archive notices, exact catalog names, dispositions,
   and discovery references. A refreshed parameter row can belong to a planet
   already confirmed. An older non-default ExoFOP candidate row can precede a
   TOI planet's confirmation, so its earliest row date alone is insufficient.
   Distinguish NASA's announced names from any additional confirmed entries
   supported by catalog evidence. Flag unresolved discrepancies.
4. If current evidence shows no confirmed additions, report the checked dates
   and stop without drafting. Otherwise record the last in-week catalog update
   as `data_through`.

## Draft and verify

- Draft `content/news/drafts/weekly-<Sunday>.md` with the spec's TOML and
  coverage line. Start the one-sentence summary with the date range. Include
  every confirmed addition with one short remark, exact catalog names, and
  source links. Distinguish discoveries, confirmations, and reclassifications.
- Give the headline and lead this week's development. Compare milestone
  wording with earlier digests and link back when continuing a story.
- Briefly cover relevant news and papers from the week. Use
  `exodata dev arxiv --from <Monday> --to <Sunday>` and review the full list.
  Check DOI and publication or acceptance status before calling a paper a
  preprint. Leave standalone paper reviews to their separate workflow.
- Check dates, article counts, names and links against the catalog and primary
  sources. Present the draft and any unresolved claims to Alex and stop for
  explicit approval. Leave draft promotion and publication until approval.
  Follow the news spec's publishing workflow, with a data upload first when
  new planet links require a newer deployed catalog.
