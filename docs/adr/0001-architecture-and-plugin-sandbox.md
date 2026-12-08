# ADR-0001: Core Architecture, Rational Timebase, FFmpeg Policy, and WASM/JS Plugin Sandbox

- **Status:** Accepted by the project director (technical choices below are open to owner review)
- **Date:** 2026-12-08
- **Owner direction decisions it implements:** `2026-12-08-motion-foundry-motion-foundry-north-star-5bfbdc`, `2026-12-08-motion-foundry-motion-foundry-audience-7ff0fd`, `2026-12-08-motion-foundry-motion-foundry-first-release-9dbbf4`, `2026-12-08-motion-foundry-motion-foundry-out-of-scope-9e7218`

## Context

Motion Foundry serves engineering teams and AI agents automating short product demos and videos from code, alongside creators editing visually in a local-first desktop studio. Both surfaces must agree on timing, transitions, titles, audio levels, and export output while keeping user media offline and protecting the host machine from untrusted plugins.

## Decisions

### 1. Dual-surface Rust core + Tauri 2 desktop shell

- **Shared Rust workspace (`crates/`):** Owns the portable project model (`mf-project`), timeline editing commands (`mf-timeline`), normalized render graph (`mf-render-graph`), sandboxed plugin host (`mf-plugin`), media adapter (`mf-media`), and headless CLI (`mf-cli`, binary `mf`).
- **Desktop studio (`apps/desktop/`, Milestone M4):** Tauri 2 shell hosting an unprivileged React + TypeScript + Vite WebView UI. All filesystem, media probing, and export operations cross typed Rust IPC commands.
- **Explicit year-1 exclusions:** No cloud hosting, no live multiplayer collaboration, no accounts, and no paid AI video/audio generation APIs.

### 2. Integer rational timebase

- All project positions, durations, trim ranges, transition handles, and audio fade envelopes use **integer ticks** against a project-level integer `timebase` (`ticks_per_second: u32`, default `60_000`).
- `60_000` ticks/second divides 24, 25, 30, 50, and 60 fps evenly (`2500`, `2400`, `2000`, `1200`, `1000` ticks/frame) and the NTSC rates `30000/1001` and `60000/1001` (`2002`, `1001` ticks/frame) and pairs with an explicit rational `FrameRate { num, den }` (for example `30/1`, `60/1`, `24/1`, or `30000/1001`) so frame-boundary arithmetic never accumulates IEEE-754 floating-point drift.
- A frame rate that does not divide the project timebase into whole ticks per frame (for example `24000/1001` at `60_000`) is rejected with a diagnostic rather than rounded; such a project picks a timebase that fits (`120_000` gives `5005` ticks/frame at `24000/1001`).
- Display pixels and WebView playback timestamps are derived views, never authoritative edit time.

### 3. Portable project contract (`schema_version = 1`)

- Projects serialize as inspectable UTF-8 JSON referencing external source media by path and optional content digest (never embedding raw media blobs into edit files).
- Missing or moved source files are diagnosed per asset without mutating or corrupting the remaining edit.
- Writes use atomic replacement: serialize, write to a temp sibling in the destination directory, sync, and rename into place.

### 4. FFmpeg / ffprobe adapter policy

- **v0.1 discovery:** Locate user-installed `ffmpeg` and `ffprobe` via explicit `MF_FFMPEG_BIN` / `MF_FFPROBE_BIN` overrides or `PATH`, verifying version >= 6.0 before executing work. Platform sidecar bundling is deferred to signed release packaging so redistribution terms (LGPL/GPL/codec patents) stay explicit per build.
- **v0.1 approved MP4 export profile:** H.264 (`libx264`, `yuv420p`) video + AAC stereo 48 kHz audio in an MP4 container with `+faststart`.
- **Execution safety:** Invoke `ffmpeg` and `ffprobe` exclusively via explicit argv arrays (zero shell interpolation), track child PIDs for clean cancellation (deleting partial temporary outputs), and finalize target MP4 files atomically only after `ffprobe` confirms expected streams.

### 5. Sandboxed WebAssembly / JavaScript plugins

- Sandboxed WebAssembly and JS plugins are enabled from day one for titles, transitions, effects, and templates.
- Plugins ship a declarative manifest (id, semver, engine compatibility range, typed editable parameters, origin, and license) alongside a WASM or JS module.
- **Strict capability isolation:** The plugin host grants **zero** direct filesystem, network, environment variable, or subprocess capabilities. Execution is bounded by deterministic memory and instruction/fuel budgets; plugins compute pure parameter/overlay/frame descriptions consumed by `mf-render-graph`.

## Consequences

- Engineering teams and AI agents can author, diff, validate, and render Motion Foundry projects headlessly in CI without launching a GUI.
- Preview and export share one canonical render graph compiled from exact integer ticks.
- Contributors can add new title or effect packs without modifying timeline or export core crates.
