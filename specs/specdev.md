# Specdev Friction

## 2026-12-03: `task approve` fails in the store

- **Doing:** recording the user's approval of draft `6p5k` (specdev 0.5.2, server 0.3.0).
- **Happened:** `specdev task approve 6p5k` printed `error: specdev-server: the task store failed: Found field 'approved', but no such field exists for table 'task' (store)`. Reads, `new`, `link` and `scope` work.
- **Effect:** the task cannot leave `draft`.
- **Likely cause:** specdev's `database/schema/task.surql` defines `task.approved`, but the store does not have it, so `surrealkit sync` has not run since the field was added.
- **Resolved:** after the user migrated the store, `task approve 6p5k` worked.
- **Suggestion:** have `specdev service health` compare the store with the schema, and name `surrealkit sync` in the error.

## 2026-12-16: approval strings have no CLI home (specdev 0.5.2)

- **Doing:** recording the user's confirmed approval and acceptance strings for `5hsj`, as the skill describes.
- **Happened:**
  - `specdev task approve 5hsj --note "..."` and `specdev task done 5hsj --approval "..."` both fail with a usage error: neither flag exists in 0.5.2.
  - `specdev task comment 5hsj --kind approval` fails with `invalid task comment kind 'approval'; expected one of: comment, report, review, remark, approval`, which lists the rejected value as valid.
- **Effect:** the history shows `draft-approved` and `accepted` without the confirmed string. The acceptance string is stored only as a plain `comment`.
- **Suggestion:** make the skill and the CLI agree. Either add `--note` / `--approval`, or drop them from the skill. Fix the `approval` comment kind or remove it from the list.

## 2026-12-20: `task link` rejects a slug as the target

- **Doing:** linking new tasks with `specdev task link first-news-article depends news-pages --version 1`.
- **Happened:** `error: specdev-server: no such task: news-pages (not_found)`. The same link with the target's id (`v5ln`) works.
- **Effect:** five links failed and had to be repeated with ids. `task link --help` says `<TO>` is "the other task's id or slug".
- **Suggestion:** resolve slugs for `<TO>` too, or change the help text.
