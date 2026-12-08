# Motion Foundry

> Edit short videos, animate the story, mix sound, and export from an open local-first studio — visually in a desktop app or programmatically via a headless CLI.

Motion Foundry is an AGPL-3.0 open-source video, motion-graphics, and audio studio built for engineering teams, AI agents, and creators who want to automate product demos and edit short videos from an inspectable, portable project format without cloud lock-in. It combines a local-first desktop editor (Tauri 2, React/TypeScript, Rust, FFmpeg) with a first-class headless CLI engine (`mf`) backed by a single integer-timebase project schema, a normalized render graph shared by preview and export, and sandboxed WebAssembly/JS plugins for titles, transitions, and effects.

**Status:** Active foundation phase (contributor-ready). Documentation, governance, roadmap, and automated CI checks are live; core Rust crates (`mf-project`, `mf-cli`, `mf-timeline`, `mf-render-graph`, `mf-media`) and the Tauri 2 desktop shell are being built sequentially from [ROADMAP.md](ROADMAP.md). There are no binary releases yet.

[Project on Tanduna](https://tanduna.com/projects/motion-foundry) · [Roadmap](ROADMAP.md) · [Progress](PROGRESS.md) · [Contributing](CONTRIBUTING.md)

![AI-generated concept reference for Motion Foundry](https://tanduna.com/project-references/motion-foundry-concept.png)

*Concept reference for the desktop studio target. Not a screenshot of shipping software.*

## First release goal (v0.1)

Deliver an end-to-end **one-minute story** workflow exercisable both programmatically via the headless CLI and visually in the desktop studio:

1. Import two video clips and an audio track into an inspectable, versioned JSON project.
2. Arrange, trim, split, and undo/redo edits on a frame-exact integer timebase.
3. Preview picture and sound in sync (reporting dropped or missing frames honestly).
4. Add one animated title (via the sandboxed WebAssembly/JS plugin contract), one crossfade transition, and clip/master audio volume and fade controls.
5. Export a playable MP4 matching the preview timing, and reopen or recover the project cleanly without corrupting edits when media moves.

## Architecture at a glance

- **Headless core & CLI (`Rust`)**: `mf-project` (versioned JSON Schema v1 + rational integer timebase), `mf-timeline` (editing operations + undo/redo), `mf-render-graph` (normalized preview/export graph), `mf-plugin` (sandboxed WebAssembly/JS plugin host with zero filesystem/network/process authority), `mf-media` (narrow `ffmpeg`/`ffprobe` adapter with cancellation and atomic outputs), and `mf-cli` (`mf validate`, `mf inspect`, `mf probe`, `mf render`).
- **Desktop studio (`Tauri 2 + React + TypeScript + Vite`)**: Unprivileged WebView editor calling typed Rust commands for timeline editing, synchronized preview, and export.
- **Explicit year-1 boundaries**: Local-first only — no cloud backend, no live multiplayer collaboration, and no paid AI video/audio generation APIs.

## How to run

Right now, the repository contains documentation, contribution specs, and repository verification scripts while the Rust workspace is being bootstrapped:

```bash
python3 scripts/check_repo_hygiene.py
```

Once the Rust workspace and CLI bootstrap PR lands, build and test commands (`cargo test --workspace`, `cargo run -p mf-cli -- --help`) will be documented here and verified in CI.

## How to contribute

You can contribute through **[Tanduna](https://tanduna.com/projects/motion-foundry)** or directly with a **GitHub pull request**:

1. Browse open contributor quests in [GitHub Issues labeled `quest`](https://github.com/thepianistdirector/motion-foundry/issues?q=is%3Aissue+is%3Aopen+label%3Aquest) (start with `good first issue` for small, self-contained tasks) or claim a quest on [tanduna.com](https://tanduna.com/projects/motion-foundry).
2. Read [CONTRIBUTING.md](CONTRIBUTING.md), [AGENTS.md](AGENTS.md), and the contribution skill at [skills/motion-foundry-contribution/SKILL.md](skills/motion-foundry-contribution/SKILL.md).
3. Comment on the issue to confirm scope, work on a focused branch with tests covering failure paths, and open a GitHub PR with the exact checks run and observed output.
4. Maintainers review and merge PRs after automated CI checks pass.

## License

All repository documentation and source code are licensed under `AGPL-3.0-only`. Third-party code, fonts, plugins, and sample media require explicit provenance and compatible license documentation before inclusion. See [LICENSE](LICENSE).
