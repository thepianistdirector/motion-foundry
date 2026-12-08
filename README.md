# Motion Foundry

> Turn studio-grade video, motion graphics, and sound mixing into git-native, code-and-GUI-interchangeable, local-first open infrastructure.

Today, video is the last major software artifact trapped in closed binary GUI silos. Engineering teams version, diff, review, and automate code, docs, and deployments on every pull request — yet shipping a 60-second launch video or product walkthrough still means dragging keyframes by hand in proprietary tools or paying cloud rendering services. **Motion Foundry** changes that: it pairs a blazing-fast, local-first desktop studio (`Tauri 2 + Rust + React/TypeScript`) with a first-class headless CLI engine (`mf`) over one inspectable, integer-timebase JSON project contract and a sandboxed WebAssembly/JS motion-plugin ecosystem. An AI agent or CI pipeline can assemble and render a release film straight from code, recordings, and templates — and a human editor can open the exact same `.mfproj.json` visually to refine spring curves, typography, and audio mixes with frame-exact preview/export parity and zero cloud lock-in.

**Status:** Foundation phase. The M1 portable project contract is merged: [ADR-0001](docs/adr/0001-architecture-and-plugin-sandbox.md), the [project JSON Schema v1](schemas/project.v1.schema.json) with conformance fixtures, and the `mf-project` Rust crate (integer 60,000 ticks/s timebase, validation, missing-media diagnostics, atomic save/reopen), all checked in CI. The `mf` CLI, the other crates (`mf-timeline`, `mf-render-graph`, `mf-plugin`, `mf-media`, `mf-motion`) and the Tauri 2 desktop studio are open quests, built in the order of [ROADMAP.md](ROADMAP.md). There are no binary releases yet.

[Project on Tanduna](https://tanduna.com/projects/motion-foundry) · [12-Month Roadmap](ROADMAP.md) · [Progress](PROGRESS.md) · [Contributing](CONTRIBUTING.md)

![AI-generated concept reference for Motion Foundry](https://tanduna.com/project-references/motion-foundry-concept.png)

*Concept reference for the desktop studio target. Not a screenshot of shipping software.*

## What Motion Foundry changes

- **Git-native video for engineering teams & AI agents:** Projects are inspectable UTF-8 JSON on an exact integer rational timebase (`60,000` ticks/sec). Diff edits in pull requests, run automated frame/audio QA lints in CI, and render deterministically from `mf render`.
- **Seamless AI-to-human handoff:** Let an agent generate the rough cut of a product demo from a PR diff and screen capture, then open the identical project in the native desktop studio to fine-tune timing, spring motion, and sound without exporting intermediate lossy files.
- **Open, zero-trust WebAssembly/JS motion ecosystem:** Build and remix animated titles, kinetic typography, code-diff animations, transitions, and effects as capability-isolated WASM/JS packages with zero direct filesystem, network, or subprocess authority.
- **100% local-first & free of lock-in (`AGPL-3.0-only`):** No cloud accounts, no mandatory cloud rendering bills, no paid AI APIs, and no proprietary project formats.

## 12-Month Arc at a Glance

See [ROADMAP.md](ROADMAP.md) for the full quarterly breakdown, observable outcomes, and what must be true to hit every milestone:

- **Q1 (`v0.1-alpha` — Deterministic Core & Headless CLI Preview):** Ratified ADR, `mf-project` schema & rational timebase, `mf` CLI (`validate`, `inspect`, `probe`, `render`), `mf-timeline` undo/redo, `mf-render-graph`, first sandboxed WASM/JS title packs (`mf-plugin`), and CI-verified headless 1-minute MP4 export.
- **Q2 (`v0.1` Release Gate → `v0.2` — Desktop Studio, 60 fps Synced Preview & Spring Motion):** Tauri 2 + React/TS desktop studio completing the full `v0.1` one-minute story (keyboard-first timeline, synchronized preview surfacing dropped frames honestly, matching MP4 export, clean reopen/recovery), followed by Bezier/spring keyframe animation (`mf-motion`) and multi-track audio mixing with auto-ducking and LUFS metering.
- **Q3 (`v0.4`–`v0.6` — GPU Compositor, Engineering-Native Tracks & Agent QA):** Real-time `wgpu` compositor with deterministic CI fallback, code-diff & terminal/Playwright recording tracks, hot-reloading WASM/JS Plugin SDK, and `mf snapshot` + automated black-frame/clipping/silence QA lints for AI agents.
- **Q4 (`v1.0` — Open Studio 1.0):** Hardware-accelerated decode/encode (with deterministic parity mode), multi-aspect reframing (16:9 / 9:16 / 1:1 from one project), nested compositions, offline caption tracks, signed macOS/Linux/Windows installers, and an open verifiable community pack catalog.

## How to run

Builds and full test suites run in GitHub Actions CI on `ubuntu-latest` for every PR. To run the same checks yourself:

```bash
# Rust: the portable project contract (mf-project)
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings

# Repository checks, quest validation and the project JSON Schema tests
python3 -m pip install -r requirements-dev.txt
python3 -B scripts/check_repo_hygiene.py
python3 -B scripts/validate_quests.py tanduna/quests.json
python3 -B -m unittest discover -s tests -p "test_*.py" -v
```

The project format is specified by [`schemas/project.v1.schema.json`](schemas/project.v1.schema.json); [`fixtures/projects/one-minute-story.valid.json`](fixtures/projects/one-minute-story.valid.json) is the canonical one-minute story. The `mf` CLI (`mf validate`, `mf inspect`) is the next quest ([MF-Q04](https://github.com/thepianistdirector/motion-foundry/issues/6)).

## How to contribute

You can contribute through **[Tanduna](https://tanduna.com/projects/motion-foundry)** or directly with a **GitHub pull request**:

1. Browse open contributor quests in [`tanduna/quests.json`](tanduna/quests.json) or [GitHub Issues labeled `quest`](https://github.com/thepianistdirector/motion-foundry/issues?q=is%3Aissue+is%3Aopen+label%3Aquest) (start with `good first issue` for self-contained starter quests) or claim a quest on [tanduna.com](https://tanduna.com/projects/motion-foundry).
2. Read [CONTRIBUTING.md](CONTRIBUTING.md), [AGENTS.md](AGENTS.md), and [skills/motion-foundry-contribution/SKILL.md](skills/motion-foundry-contribution/SKILL.md).
3. Claim the task by commenting on its GitHub issue, write a failing test first, keep the diff within the quest's scope paths, and open a PR with exact observed check results.

## License

All repository documentation and source code are licensed under `AGPL-3.0-only`. Third-party code, plugins, fonts, and sample media require explicit provenance and compatible license documentation before inclusion. See [LICENSE](LICENSE).
