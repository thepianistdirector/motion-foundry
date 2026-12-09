# Progress

Current factual status of Motion Foundry. Updated on every merged PR.

## Implemented

- **T1 (PR #2, merged `31ba018`):** Contributor-ready docs (`README.md`, `ROADMAP.md`, `AGENTS.md`, `CONTRIBUTING.md`, `AGENT-WORK.md`, `skills/motion-foundry-contribution/SKILL.md`), owner-ratified direction, `LICENSE` leading-whitespace cleanup (`AGPL-3.0`), `PROGRESS.md`, `BLOCKERS.md`, hygiene checks, and `review-bound` CI workflows.
- **T2 (PR #13, merged `ba46a2f`):** 10 initial Tanduna contributor quests (`tanduna/quests.json`), quest schema/DAG validator tests, and matching GitHub issues #3–#12.
- **T2b (PR #16, merged `3fda44e`):** 12-month vision and Q1–Q4 roadmap across `README.md`, `ROADMAP.md` and `AGENTS.md`, laddering quests `MF-Q11` (#14) and `MF-Q12` (#15), and the `review-bound` publisher moved to default-branch `workflow_run` / `issue_comment` triggers.
- **T3a (PR #17, merged `e65e007`):** The M1 portable project contract: ADR-0001 (`MF-Q02` / #4), `schemas/project.v1.schema.json` with valid, schema-invalid and semantic-invalid conformance fixtures (`MF-Q01` / #3), and the `mf-project` crate (`MF-Q03` / #5): integer rational timebase, versioned project model, full validation (references, trims, overlaps, track kinds, centred crossfade handles, fades, 2^53 tick cap), per-asset missing-media diagnostics, canonical JSON and atomic save/reopen. Adds the Rust CI job (test, fmt, clippy) on `ubuntu-latest` and a `status` field in `tanduna/quests.json`.

- **T3b (PR #18, merged `84e0429`):** Post-merge sync: quest scope paths include `Cargo.toml` / `Cargo.lock`, Tanduna task ids in `tanduna/quests.json`, README / PROGRESS / BLOCKERS up to date.

## In Progress

- **T5 (PR #51, open):** The first quarter planned in plain words and as quests: a readable 3-month, 12-month, 3-year and 5-year roadmap in `README.md`, `ROADMAP.md` and `tanduna/roadmap.json`; six two-week waves (`W1`..`W6`, 8 December 2026 to 1 March 2027) with 57 agent-sized quests in `tanduna/quests.json` (issues #6–#12, #14, #15, #19–#50, #52–#67); the intended wave grouping with Tanduna task ids in `tanduna/quarter-plan.json`; a validator for waves and quest sizes; and Codex-made project images in `docs/assets/tanduna/` (listed in `images.json`). On Tanduna, all 57 quests are published: `MF-Q04`, `MF-Q05`, `MF-Q09` and `MF-Q11` in a first Wave 1 plan, and the other 53 in the quarter plan (publication `tpub_3d91e85692a329276749257eb089af8c`, self-review passed). On 9 December 2026 a quality review re-planned the quarter (PR #69, open): 48 quests merged into 17 bigger ones (`MF-Q61`..`MF-Q77`, issues #70–#86), five moved unchanged, and one added (`MF-Q78`, #87). The re-planned quarter plan is published on Tanduna as `tpub_c5f9ec91186b1a96a867d9ef951bae1d` (self-review passed); the 53 replaced quests are superseded there and marked `superseded` in `tanduna/quests.json`. The quarter now has 27 open quests.

## Next Up

Quests are claimed on their GitHub issue so contributors do not collide. The waves follow [ROADMAP.md](ROADMAP.md#engineering-milestones-and-quests):

- **W1 · Read media and check projects (8–21 Dec):** `MF-Q04` (`mf validate` / `mf inspect`), `MF-Q05` (`mf-timeline`), `MF-Q11` (`mf-motion`), `MF-Q61` (`mf probe`), `MF-Q63` (real media in CI and `dev_doctor`), `MF-Q68` (format reference and examples).
- **W2–W6:** terminal editing commands, safe edits, the render plan and the plugin sandbox, title plugins and exact export, `mf render`, and CI proof of four sample videos (see [ROADMAP.md](ROADMAP.md#engineering-milestones-and-quests)).

## Not Yet Implemented

- Rust crates beyond `mf-project` (`mf-cli`, `mf-timeline`, `mf-render-graph`, `mf-plugin`, `mf-media`)
- Sandboxed WebAssembly/JS plugin host and sample packs
- Tauri 2 + React/TypeScript desktop studio and synchronized preview
- End-to-end 1-minute sample project and playable MP4 export proof
