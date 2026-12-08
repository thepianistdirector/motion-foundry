# Progress

Current factual status of Motion Foundry. Updated on every merged PR.

## Implemented

- **T1 (PR #2, merged `31ba018`):** Contributor-ready docs (`README.md`, `ROADMAP.md`, `AGENTS.md`, `CONTRIBUTING.md`, `AGENT-WORK.md`, `skills/motion-foundry-contribution/SKILL.md`), owner-ratified direction, `LICENSE` leading-whitespace cleanup (`AGPL-3.0`), `PROGRESS.md`, `BLOCKERS.md`, hygiene checks, and `review-bound` CI workflows.

## In Progress

- **T2:** Publish Tanduna contributor quests (`tanduna/quests.json`), quest schema/DAG validator tests, and matching GitHub issues #3–#12 (`quest` and `good first issue` labels).

## Next Up

Work is claimed via the linked GitHub issue so the project director and external contributors do not collide on the same crate or file scope:

- **T3 (`MF-Q02` / #4, `MF-Q01` / #3, `MF-Q03` / #5):** Ratify ADR-0001, publish portable project JSON Schema v1, and bootstrap the Rust Cargo workspace (`mf-project`) with Rust CI.
- **T4 (`MF-Q04` / #6):** Implement headless CLI commands (`mf validate`, `mf inspect`) for engineering teams and AI agents.
- **T5 (`MF-Q05` / #7):** Implement `mf-timeline` editing operations and deterministic undo/redo.
- **T6 (`MF-Q06` / #8):** Implement `mf-render-graph` compiler for cuts, crossfade handles, and audio mix.
- **T7 (`MF-Q07` / #9):** Implement sandboxed WebAssembly/JS plugin host (`mf-plugin`) and two sample packs.
- **T8 (`MF-Q08` / #10, `MF-Q09` / #11):** Implement `mf-media` FFmpeg/ffprobe adapter (`mf probe`, `mf render`) and synthetic CC0 one-minute sample media generator.

## Not Yet Implemented

- Rust crates (`mf-project`, `mf-cli`, `mf-timeline`, `mf-render-graph`, `mf-plugin`, `mf-media`)
- Sandboxed WebAssembly/JS plugin host and sample packs
- Tauri 2 + React/TypeScript desktop studio and synchronized preview
- End-to-end 1-minute sample project and playable MP4 export proof
