# Progress

Current factual status of Motion Foundry. Updated on every merged PR.

## Implemented

- Repository governance, AGPL-3.0-only license, ratified direction ([ROADMAP.md](ROADMAP.md)), contributor docs ([CONTRIBUTING.md](CONTRIBUTING.md), [AGENTS.md](AGENTS.md)), and automated hygiene/review-bound CI workflows (landed in T1).

## In Progress

- **T1:** Contributor-ready docs, owner-ratified direction, license leading-whitespace cleanup, and CI/review-bound workflows.

## Next Up

- **T2:** Publish Tanduna contributor quests (`tanduna/quests.json`), quest schema/DAG validator tests, and matching GitHub issues (`quest` / `good first issue`).
- **T3:** Ratify ADR-0001 and bootstrap Rust Cargo workspace (`mf-project`, `mf-cli`) with Rust CI.
- **T4:** Implement portable project schema v1, integer rational timebase, missing-media diagnostics, and atomic save/reopen.
- **T5–T8:** Headless CLI (`validate`, `inspect`), timeline editing engine + undo/redo, normalized render graph, and FFmpeg/ffprobe headless MP4 export proof.

## Not Yet Implemented

- Rust crates (`mf-project`, `mf-cli`, `mf-timeline`, `mf-render-graph`, `mf-plugin`, `mf-media`)
- Sandboxed WebAssembly/JS plugin host and sample packs
- Tauri 2 + React/TypeScript desktop studio and synchronized preview
- End-to-end 1-minute sample project and playable MP4 export proof
