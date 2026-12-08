# Progress

Current factual status of Motion Foundry. Updated on every merged PR.

## Implemented

- **T1 (PR #2, merged `31ba018`):** Contributor-ready docs (`README.md`, `ROADMAP.md`, `AGENTS.md`, `CONTRIBUTING.md`, `AGENT-WORK.md`, `skills/motion-foundry-contribution/SKILL.md`), owner-ratified direction, `LICENSE` leading-whitespace cleanup (`AGPL-3.0`), `PROGRESS.md`, `BLOCKERS.md`, hygiene checks, and `review-bound` CI workflows.

## In Progress

- **T2:** Publish Tanduna contributor quests (`tanduna/quests.json`), quest schema/DAG validator tests, and matching GitHub issues #3–#12 (`quest` and `good first issue` labels).

## Next Up

- **T3:** Ratify ADR-0001 and bootstrap Rust Cargo workspace (`mf-project`, `mf-cli`) with Rust CI.
- **T4:** Implement portable project schema v1, integer rational timebase, missing-media diagnostics, and atomic save/reopen.
- **T5–T8:** Headless CLI (`validate`, `inspect`), timeline editing engine + undo/redo, normalized render graph, and FFmpeg/ffprobe headless MP4 export proof.

## Not Yet Implemented

- Rust crates (`mf-project`, `mf-cli`, `mf-timeline`, `mf-render-graph`, `mf-plugin`, `mf-media`)
- Sandboxed WebAssembly/JS plugin host and sample packs
- Tauri 2 + React/TypeScript desktop studio and synchronized preview
- End-to-end 1-minute sample project and playable MP4 export proof
