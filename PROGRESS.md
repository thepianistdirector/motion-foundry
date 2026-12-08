# Progress

Current factual status of Motion Foundry. Updated on every merged PR.

## Implemented

- **T1 (PR #2, merged `31ba018`):** Contributor-ready docs (`README.md`, `ROADMAP.md`, `AGENTS.md`, `CONTRIBUTING.md`, `AGENT-WORK.md`, `skills/motion-foundry-contribution/SKILL.md`), owner-ratified direction, `LICENSE` leading-whitespace cleanup (`AGPL-3.0`), `PROGRESS.md`, `BLOCKERS.md`, hygiene checks, and `review-bound` CI workflows.
- **T2 (PR #13, merged `ba46a2f`):** 10 initial Tanduna contributor quests (`tanduna/quests.json`), quest schema/DAG validator tests, and matching GitHub issues #3–#12.
- **T2b (PR #16, merged `3fda44e`):** 12-month vision and Q1–Q4 roadmap across `README.md`, `ROADMAP.md` and `AGENTS.md`, laddering quests `MF-Q11` (#14) and `MF-Q12` (#15), and the `review-bound` publisher moved to default-branch `workflow_run` / `issue_comment` triggers.
- **T3a (PR #17, merged `e65e007`):** The M1 portable project contract: ADR-0001 (`MF-Q02` / #4), `schemas/project.v1.schema.json` with valid, schema-invalid and semantic-invalid conformance fixtures (`MF-Q01` / #3), and the `mf-project` crate (`MF-Q03` / #5): integer rational timebase, versioned project model, full validation (references, trims, overlaps, track kinds, centred crossfade handles, fades, 2^53 tick cap), per-asset missing-media diagnostics, canonical JSON and atomic save/reopen. Adds the Rust CI job (test, fmt, clippy) on `ubuntu-latest` and a `status` field in `tanduna/quests.json`.

## In Progress

- **T3b:** Post-merge sync: quest scope paths include `Cargo.toml` / `Cargo.lock` where a quest adds a crate (CI runs `--locked`), Tanduna task ids in `tanduna/quests.json`, and README / PROGRESS / BLOCKERS brought up to date.

## Next Up

Work is claimed via the linked GitHub issue so the project director and external contributors do not collide on the same crate or file scope:

- **T4 (`MF-Q04` / #6):** Implement headless CLI commands (`mf validate`, `mf inspect`) for engineering teams and AI agents.
- **T5 (`MF-Q05` / #7):** Implement `mf-timeline` editing operations and deterministic undo/redo.
- **T6 (`MF-Q06` / #8):** Implement `mf-render-graph` compiler for cuts, crossfade handles, and audio mix.
- **T7 (`MF-Q07` / #9):** Implement sandboxed WebAssembly/JS plugin host (`mf-plugin`) and two sample packs.
- **T8 (`MF-Q08` / #10, `MF-Q09` / #11):** Implement `mf-media` FFmpeg/ffprobe adapter (`mf probe`, `mf render`) and synthetic CC0 one-minute sample media generator.

## Not Yet Implemented

- Rust crates beyond `mf-project` (`mf-cli`, `mf-timeline`, `mf-render-graph`, `mf-plugin`, `mf-media`)
- Sandboxed WebAssembly/JS plugin host and sample packs
- Tauri 2 + React/TypeScript desktop studio and synchronized preview
- End-to-end 1-minute sample project and playable MP4 export proof
