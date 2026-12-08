# Progress

Current factual status of Motion Foundry. Updated on every merged PR.

## Implemented

- **T1 (PR #2, merged `31ba018`):** Contributor-ready docs (`README.md`, `ROADMAP.md`, `AGENTS.md`, `CONTRIBUTING.md`, `AGENT-WORK.md`, `skills/motion-foundry-contribution/SKILL.md`), owner-ratified direction, `LICENSE` leading-whitespace cleanup (`AGPL-3.0`), `PROGRESS.md`, `BLOCKERS.md`, hygiene checks, and `review-bound` CI workflows.
- **T2 (PR #13, merged `ba46a2f`):** 10 initial Tanduna contributor quests (`tanduna/quests.json`), quest schema/DAG validator tests, and matching GitHub issues #3–#12.
- **T2b (PR #16, merged `3fda44e`):** 12-month vision and Q1–Q4 roadmap across `README.md`, `ROADMAP.md` and `AGENTS.md`, laddering quests `MF-Q11` (#14) and `MF-Q12` (#15), and the `review-bound` publisher moved to default-branch `workflow_run` / `issue_comment` triggers.
- **T3a (PR #17, merged `e65e007`):** The M1 portable project contract: ADR-0001 (`MF-Q02` / #4), `schemas/project.v1.schema.json` with valid, schema-invalid and semantic-invalid conformance fixtures (`MF-Q01` / #3), and the `mf-project` crate (`MF-Q03` / #5): integer rational timebase, versioned project model, full validation (references, trims, overlaps, track kinds, centred crossfade handles, fades, 2^53 tick cap), per-asset missing-media diagnostics, canonical JSON and atomic save/reopen. Adds the Rust CI job (test, fmt, clippy) on `ubuntu-latest` and a `status` field in `tanduna/quests.json`.

- **T3b (PR #18, merged `84e0429`):** Post-merge sync: quest scope paths include `Cargo.toml` / `Cargo.lock`, Tanduna task ids in `tanduna/quests.json`, README / PROGRESS / BLOCKERS up to date.

## In Progress

- **T5:** The first quarter planned in plain words and as quests: a readable 3-month, 12-month, 3-year and 5-year roadmap in `README.md` and `ROADMAP.md`, seven waves (`W1`..`W7`, 8 December 2026 to 8 March 2027) with 40 agent-sized quests in `tanduna/quests.json` (issues #6–#11, #14, #15, #19–#50), a validator for waves and quest sizes, and Codex-made project images in `docs/assets/`.

## Next Up

Quests are claimed on their GitHub issue so contributors do not collide. Wave 1 is published on Tanduna; waves 2–7 follow the order in [ROADMAP.md](ROADMAP.md#engineering-milestones-and-quests):

- **W1 · Check a project from the command line:** `MF-Q04` (`mf validate` / `mf inspect`), `MF-Q05` (`mf-timeline`), `MF-Q09` (sample media generator), `MF-Q11` (`mf-motion`).
- **W2 · Read real media files:** `MF-Q08`, `MF-Q13`..`MF-Q18`.
- **W3–W7:** editing commands, the render plan, title plugins, `mf render`, and the CI proof of the one-minute story.

## Not Yet Implemented

- Rust crates beyond `mf-project` (`mf-cli`, `mf-timeline`, `mf-render-graph`, `mf-plugin`, `mf-media`)
- Sandboxed WebAssembly/JS plugin host and sample packs
- Tauri 2 + React/TypeScript desktop studio and synchronized preview
- End-to-end 1-minute sample project and playable MP4 export proof
