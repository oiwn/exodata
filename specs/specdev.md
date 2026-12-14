# Specdev Friction

## 2026-12-03: `task approve` fails in the store

- **Doing:** recording the user's approval of draft `6p5k` (specdev 0.5.2, server 0.3.0).
- **Happened:** `specdev task approve 6p5k` printed `error: specdev-server: the task store failed: Found field 'approved', but no such field exists for table 'task' (store)`. Reads, `new`, `link` and `scope` work.
- **Effect:** the task cannot leave `draft`.
- **Likely cause:** specdev's `database/schema/task.surql` defines `task.approved`, but the store does not have it, so `surrealkit sync` has not run since the field was added.
- **Resolved:** after the user migrated the store, `task approve 6p5k` worked.
- **Suggestion:** have `specdev service health` compare the store with the schema, and name `surrealkit sync` in the error.
