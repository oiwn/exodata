# AGENTS.md

## Purpose
This file defines agent workflow and points to project specifications. Implementation details live in `specs/` (not here).

## Read First
- `specs/overview.md` — project status, entry points, and links to all specs
- `specs/ctx.md` — current task context / working notes; treat it as temporary context for the active task and clean it up when the task is finished and the content is no longer needed

## Workflow Guidelines
1. Prefer specifications over code when behavior is unclear.
2. If specs and code diverge, ask for clarification or update specs before changing behavior.
3. Keep specs purely technical (implementation details, interfaces, expected outputs). Avoid scientific/astrophysics explanations.
4. When adding a new subsystem or feature, add/update the relevant spec in `specs/`.
5. Keep AGENTS.md high-level; do not duplicate implementation details from specs.
6. Use the modern Rust module layout: a parent module is `name.rs` and its
   children live in `name/`. Do not add `mod.rs`; migrate an existing
   `mod.rs` when touching that module as part of a scoped refactor.
7. Choose string ownership from data lifetime: use `&str` for borrowed input
   and `&'static str` for compile-time constants; retain `String` for owned,
   deserialized, generated, mutable, or cross-boundary data. Do not introduce
   artificial lifetimes merely to avoid an allocation.
8. When Rust formatting is needed, run `cargo fmt --all`; do not hand-edit code
   to imitate rustfmt output. Use `cargo fmt --all -- --check` only to verify an
   already formatted tree.
9. Clippy scope: use `cargo lx` — the repo alias for
   `clippy --workspace --all-targets --all-features` — so terminal, editor
   (rust-analyzer), the prek hook, and the Justfile all evaluate the same
   warnings.
10. Edit files with the harness's structured patch instrument (for example
    `apply_patch` or the edit tool), not with ad-hoc shell scripts
    (`python3`/`perl` heredocs, `sed -i`) that replace blocks of text.
    Scripted rewrites silently no-op on formatting drift, bypass diff
    review, and damage surrounding code when they half-match.

## Project Development Skills

- [exodata-checks](.agents/skills/exodata-checks/SKILL.md) — choose focused
  Rust, API, build, browser, or documentation verification.
- [exodata-data](.agents/skills/exodata-data/SKILL.md) — inspect local data and
  perform authorized NASA conversion/refresh workflows using Justfile recipes.
- [prose-generation](.agents/skills/prose-generation/SKILL.md) — prepare stellar-host
  prose inputs and conduct bounded, evidence-based generation experiments.
- [weekly-news](.agents/skills/weekly-news/SKILL.md) — verify Sunday catalog
  additions and draft the weekly digest for operator approval.

Read the relevant skill when performing these tasks. Technical contracts stay
in `specs/`; deployment details stay in `DEPLOY.md`. Add future project skills
to the explicit allowlist in `.agents/skills/.gitignore`. External skills and
generated public catalog-skill installations remain local and ignored.

## Agent Rules
1. **Explicit Instruction Compliance:** Do not perform actions (file edits or command execution) without explicit user request.
2. **Confidence Threshold:** If below ~70% confidence about a request or outcome, stop and ask for clarification.
3. **Response Style Preference:** Prefer single-view answers; if possible, keep responses short enough to fit on one page.
4. **Fixtures Are Not Source of Truth:** Treat test fixtures as stable sample material for testing only. Do not infer or enforce behavior from exact fixture numbers when those numbers only reflect a sampled snapshot of the live dataset.
5. **User-Managed Commits:** Do not stage or commit changes. The user handles Git staging and commits unless they explicitly ask the agent to perform a specific Git action. Commit messages the agent proposes describe the change itself and never include specdev task ids.
6. **User-Run Destructive Actions:** The user prefers to run commits and destructive actions (deleting files or folders, removing git worktrees, `rm -rf`, resets, force operations, deploys, rollbacks) themselves. Give the exact command instead of running it.
7. **No Infrastructure Internals:** Never write server IP addresses, origin hostnames, private ports, credentials, or similar infrastructure internals into tracked files (specs, docs, AGENTS.md, code comments). Refer to hosts by SSH alias (for example `exodata-vps`) or public domain instead.
8. **Orchestrator Delegates:** When worker agents are available, the orchestrator always hands work to them instead of doing it itself. Check for workers before starting a task. The orchestrator writes the briefs, reviews the results, and brings decisions to the user.

## Behavioral Guidelines

These guidelines bias toward caution over speed. For trivial tasks, use judgment.

### Think Before Coding

Do not assume or hide confusion. Surface assumptions and tradeoffs before implementing.

- State assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them instead of choosing silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop, name what is confusing, and ask.

### Simplicity First

Write the minimum code that solves the requested problem.

- Do not add features beyond what was asked.
- Do not add abstractions for single-use code.
- Do not add flexibility or configurability that was not requested.
- Do not add error handling for impossible scenarios.
- If a change is becoming much larger than necessary, simplify before continuing.

### Surgical Changes

Touch only what the request requires. Clean up only issues introduced by the current change.

- Do not improve adjacent code, comments, or formatting opportunistically.
- Do not refactor unrelated code.
- Match existing style, even when another style seems preferable.
- If unrelated dead code is noticed, mention it instead of deleting it.
- Remove imports, variables, or functions only when the current change made them unused.
- Every changed line should trace directly to the user's request.

### Goal-Driven Execution

Turn implementation tasks into verifiable goals.

- For bug fixes, prefer a reproducing test before the fix when practical.
- For validation changes, test invalid inputs and expected failures.
- For refactors, verify behavior before and after when feasible.
- For multi-step tasks, state a brief plan with a verification check for each step.
- Prefer the fastest meaningful manual check once a feature is runnable. If the
  manual check fails, stop broad test/diff loops and fix the observed behavior
  directly.
- Once a change compiles, do not start additional broad verification loops before
  the fastest meaningful manual check. If the user is expected to run the app or
  inspect the UI manually, stop and hand them the exact command/URL/checklist
  instead of continuing with more automated checks.

Strong success criteria allow independent progress. Weak criteria require clarification before coding.

<!-- BEGIN specdev -->
## specdev

This project uses **specdev** (specification-driven development). Load the
specdev skill when starting a session, continuing from specs, or picking up a
task. Always read `specs/overview.md` and `specs/ctx.md` before coding.
<!-- END specdev -->

