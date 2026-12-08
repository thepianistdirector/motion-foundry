# Motion Foundry Roadmap

This roadmap captures the ratified direction, release goals, and ordered milestones for Motion Foundry. Every milestone lists observable outcomes. Tasks move to complete only after tests and CI pass on merged code; see [PROGRESS.md](PROGRESS.md) for current implementation state.

## 12-Month North Star

Build an open, local-first video, motion-graphics, and audio studio that pairs two first-class surfaces over one shared engine `(owner: 2026-12-08-motion-foundry-motion-foundry-north-star-5bfbdc)`:

1. **Headless CLI & portable project engine (`mf`)**: An inspectable, versioned JSON project schema, rational integer timebase, normalized render graph, and deterministic FFmpeg export pipeline so edits can be authored, diffed, tested, and rendered from code or automation.
2. **Local-first desktop studio (`Tauri 2 + Rust + React/TypeScript`)**: A fast, keyboard-usable timeline, synchronized preview, and visual motion/audio editor backed by the exact same Rust core and render graph.
3. **Sandboxed WebAssembly/JS plugin ecosystem**: Inspectable, portable title, transition, effect, and template packs executing in a capability-isolated sandbox with zero direct filesystem, network, or process authority `(owner: 2026-12-08-motion-foundry-motion-foundry-out-of-scope-9e7218)`.

## Primary Users & Contributors

Engineering teams and AI agents automating product demos and short videos from code with an inspectable, deterministic project format — alongside open-source Rust, TypeScript, and media-tooling contributors building the desktop editor and plugin ecosystem `(owner: 2026-12-08-motion-foundry-motion-foundry-audience-7ff0fd)`.

## First Release (`v0.1`) Proof Criteria

The `v0.1` release must prove one **end-to-end one-minute story** `(owner: 2026-12-08-motion-foundry-motion-foundry-first-release-9dbbf4)`:

- Import two video clips and an audio track into a versioned portable project file.
- Arrange, trim, split, reorder, and undo/redo edits without referencing out-of-bounds source media.
- Preview picture and sound in sync while surfacing dropped or missing frames explicitly.
- Apply one animated title (via the sandboxed plugin contract), one crossfade transition (validating clip handle lengths), and clip/master volume, mute, and fade controls.
- Export a playable MP4 using the same timing and render graph as preview, with explicit progress states, clean cancellation, and atomic output finalization.
- Reopen and recover the project reliably, reporting moved or missing media per asset without corrupting the rest of the edit.

## Year-1 Scope Boundaries

- **In scope from day one:** Headless CLI + portable JSON schema, deterministic FFmpeg/ffprobe adapter, Tauri 2 + React/TS desktop shell, and **sandboxed WebAssembly/JS plugins** with strict capability isolation `(owner: 2026-12-08-motion-foundry-motion-foundry-out-of-scope-9e7218)`.
- **Explicitly out of scope in year 1:** Cloud hosting, live multiplayer collaboration, user accounts, and paid AI video/audio generation APIs `(owner: 2026-12-08-motion-foundry-motion-foundry-out-of-scope-9e7218)`.

## Milestones

Historical task IDs (`MF-01` through `MF-06`) from the initial planning outline are preserved in parentheses so prior references remain traceable.

> **Explicit dependency reordering (owner-ratified 2026-12-08):** The initial outline sequenced desktop preview (`MF-03`) before export (`MF-05`). Because the owner ratified a dual CLI + desktop north star targeting engineering teams and AI agents first `(owner: 2026-12-08-motion-foundry-motion-foundry-north-star-5bfbdc, 2026-12-08-motion-foundry-motion-foundry-audience-7ff0fd)`, headless CLI MP4 export (`M3` / `MF-05`) now ships immediately after the normalized render graph (`M2`), and the Tauri 2 desktop shell with synchronized visual preview (`M4` / `MF-03`) builds on the same render graph next. Preview/export parity remains a required invariant across `M3` and `M4`.

### M1: Foundation & Portable Project Contract (`MF-01`)

**Observable outcome:** A versioned, inspectable project format with an integer rational timebase and a headless CLI that validates projects and diagnoses missing media without launching a GUI.

- Ratify architecture ADR (Rust workspace, integer timebase, FFmpeg/ffprobe discovery/sidecar policy, sandboxed WASM/JS plugin capability model).
- Ship `mf-project` crate + `schemas/project.v1.schema.json` + cross-language conformance fixtures.
- Implement atomic project save/reopen and non-destructive per-asset missing-media reporting.
- Ship `mf validate` and `mf inspect` CLI commands with human and JSON outputs for engineering teams and AI agents.

### M2: Editing Core & Normalized Render Graph (`MF-02`, `MF-04` core)

**Observable outcome:** Projects can be edited programmatically and deterministically with full undo/redo, compiled into a normalized render graph, and extended through sandboxed WebAssembly/JS title/effect plugins.

- Ship `mf-timeline` crate: import, trim, split, reorder, delete, snapping, strict source-bounds invariants, and exact undo/redo command stack.
- Ship `mf-render-graph` crate: compile project timeline into a normalized, frame-exact graph shared by preview and export, covering cuts, animated titles, crossfade handle validation, and clip/master audio volume, mute, and fades.
- Ship `mf-plugin` host contract: sandboxed WebAssembly/JS execution with memory/fuel limits and zero filesystem, network, or process access, plus two sample title/effect packs proving the core requires no edits to add a second pack.

### M3: Deterministic Media Adapter & Headless MP4 Export (`MF-05`)

**Observable outcome:** `mf probe` and `mf render` produce a verified, playable one-minute MP4 from lawful synthetic/sample media with structured progress, clean cancellation, and atomic file finalization.

- Ship `mf-media` crate wrapping `ffprobe` and `ffmpeg` via strict argv invocation (never shell interpolation).
- Implement queued, rendering, muxing, completed, cancelled, and failed progress states; guarantee cancellation leaves no partial file labeled complete.
- Prove end-to-end export of a 1-minute sample project (2 video clips + audio + animated title + crossfade + volume fade) in CI and verify output duration, video stream, and audio stream with `ffprobe`.

### M4: Desktop Studio, Synchronized Preview & Contributor Sample Gallery (`MF-03`, `MF-06`)

**Observable outcome:** Contributors and creators can open the same sample project in the Tauri 2 desktop studio, edit on a keyboard-accessible timeline, preview picture and audio in sync, and export the exact same MP4.

- Bootstrap Tauri 2 + React + TypeScript + Vite desktop shell with unprivileged WebView IPC to Rust commands.
- Implement keyboard-accessible timeline UI (zoom, scroll, playhead, trim, split, undo/redo) and reduced-motion support.
- Implement synchronized video/audio preview driven by `mf-render-graph`, surfacing any dropped frame or preview slowdown visibly.
- Publish the lawful one-minute sample project, end-to-end tutorial, and plugin authoring guide distinguishing bundled vs. community packs honestly.

## Completion Evidence

A milestone or quest is marked complete only after its acceptance criteria are proven in merged code with passing automated tests and CI checks. Plans and local drafts are not completion evidence.
