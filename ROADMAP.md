# Motion Foundry Roadmap

This roadmap defines Motion Foundry's 12-month vision, the quarterly arc from foundation to `v1.0`, what must be true to get there, and the observable outcomes required at each milestone. Every item moves to complete only after merged code and passing CI verify it; see [PROGRESS.md](PROGRESS.md) for current factual status.

## Why Motion Foundry Exists (What Changes for Users)

Video is the last major software artifact still trapped in opaque, binary, mouse-only silos. Engineering teams can version, diff, test, review, and deploy code, documentation, and web apps automatically on every pull request — yet producing a sharp 60-second launch video, changelog walkthrough, or developer demo still forces teams into proprietary desktop suites or metered cloud rendering APIs. And while AI agents can write production code and record live product sessions, they have no deterministic, studio-grade video and motion engine they can edit programmatically and hand cleanly to humans.

**Motion Foundry replaces that split with one open, local-first engine.** A developer or AI agent can generate, patch, QA-check, and render a studio-grade product film directly from a Git repository — and a human editor can open that exact same `.mfproj.json` in a fast native desktop studio to refine spring curves, kinetic typography, transitions, and sound mixes with bit-exact preview/export parity. Zero cloud lock-in, zero per-minute render bills, and an open ecosystem of capability-isolated WebAssembly/JS motion plugins that anyone can share and remix.

## 12-Month Vision (December 2026 → December 2027)

By month 12, Motion Foundry becomes the **open-source successor to After Effects, CapCut, and cloud video-as-code pipelines for engineering teams, AI agents, and creators** `(owner: 2026-12-08-motion-foundry-motion-foundry-north-star-5bfbdc, 2026-12-08-motion-foundry-motion-foundry-audience-7ff0fd, 2026-12-08-motion-foundry-motion-foundry-ambition-direct-20d44a)`:

1. **Automated release cinema in CI:** Any software repository can turn a pull request diff, live Playwright/terminal capture, narration/music track, and motion template into a studio-grade 60 fps launch video via `mf render`, with automated visual/audio QA lints and deterministic output.
2. **60 fps local-first desktop studio (`Tauri 2 + Rust + React/TypeScript`):** Open any CLI- or agent-authored project instantaneously on macOS, Linux, or Windows; edit on a keyboard-first timeline with spring/Bezier keyframe graphs, multi-track audio mixing, and GPU-composited preview that matches headless export frame for frame.
3. **Open WebAssembly/JS motion-plugin ecosystem:** Anyone can author and install kinetic typography, UI callouts, code-diff animators, transitions, and visualizers as sandboxed WASM/JS packages with hot-reload authoring DX and zero direct filesystem, network, or subprocess authority `(owner: 2026-12-08-motion-foundry-motion-foundry-out-of-scope-9e7218)`.
4. **AI-agent-native editing & self-verification:** Structured CLI commands (`mf validate`, `mf inspect`, `mf edit`, `mf snapshot`, `mf render`) let AI agents edit timelines declaratively, inspect exact boundary frames and loudness metrics, and verify their own cuts before a human ever hits play.

### Explicit Year-1 Scope Boundaries

- **In scope from day one:** Dual headless CLI + Tauri 2 desktop studio over one Rust core, deterministic FFmpeg/ffprobe export, GPU compositing with deterministic software parity, and **sandboxed WebAssembly/JS plugins** `(owner: 2026-12-08-motion-foundry-motion-foundry-out-of-scope-9e7218)`.
- **Out of scope in year 1:** Cloud hosting, user accounts, live multiplayer collaboration, and paid AI video/audio generation APIs `(owner: 2026-12-08-motion-foundry-motion-foundry-out-of-scope-9e7218)`.

### What Must Be True to Hit This Vision

This vision is deliberately aggressive. Reaching it in 12 months requires five hard engineering bets to hold simultaneously:

1. **Exact integer-tick timing everywhere:** Every cut, trim, keyframe, transition handle, and audio fade lives in rational integer ticks (`60,000` ticks/sec) so preview, CLI export, and cross-OS renders never drift.
2. **One normalized render graph for every backend:** CPU FFmpeg filtergraphs (Q1), real-time `wgpu` GPU compositing (Q3), and hardware encoders (Q4) all compile from the same canonical `mf-render-graph` contract and pass frame-boundary conformance tests.
3. **Fast, zero-trust WASM/JS plugin ABI:** Sandboxed plugins must execute with sub-millisecond per-frame evaluation overhead under strict memory/fuel caps while exposing zero host filesystem, network, or process authority.
4. **Developer-grade capture & verification ergonomics:** Engineering teams will only adopt Motion Foundry in CI if ingesting screen/terminal recordings, animating code diffs, and running automated black-frame/clipping/sync lints takes minutes, not days.
5. **Clean crate isolation for high-parallelism open-source execution:** Narrow, contract-tested crates let strangers on Tanduna and GitHub ship independent vertical slices concurrently without stepping on each other.

---

## Quarterly Roadmap & Observable Outcomes

Historical task IDs (`MF-01` through `MF-06`) from the initial outline are preserved in parentheses so earlier references remain traceable.

> **Explicit dependency reordering (owner-ratified 2026-12-08):** The initial outline sequenced desktop preview (`MF-03`) before export (`MF-05`). Because the owner ratified a dual CLI + desktop north star targeting engineering teams and AI agents first `(owner: 2026-12-08-motion-foundry-motion-foundry-north-star-5bfbdc, 2026-12-08-motion-foundry-motion-foundry-audience-7ff0fd)`, headless CLI MP4 export (`M3` / `MF-05`) ships ahead of the Tauri 2 desktop shell (`M4` / `MF-03`), both consuming the identical `mf-render-graph` contract.

### Q1 (Months 1–3): Deterministic Core & Headless CLI Preview (`v0.1-alpha`)

**What a user or agent can do at the end of Q1:** Author, validate, edit, undo/redo, and headlessly render a **one-minute story** (2 video clips + audio track + 1 sandboxed WASM/JS animated title + 1 crossfade + clip/master volume & fades) into a verified playable MP4 in CI, and reopen/recover cleanly when source media moves. (This is the headless CLI preview; the full ratified `v0.1` release gate closes in Q2 M4 once the desktop timeline and synchronized visual preview match headless export end-to-end.)

#### M1 — Foundation & Portable Project Contract (`MF-01`)
- **Observable outcomes:**
  - Ratified `ADR-0001` defining the rational integer timebase, FFmpeg/ffprobe policy, approved MP4 profile, and WASM/JS plugin capability model (`MF-Q02`).
  - Versioned `schemas/project.v1.schema.json` with valid/invalid conformance fixtures (`MF-Q01`).
  - `mf-project` Rust crate with exact frame-boundary arithmetic, atomic save/reopen, and non-destructive per-asset missing-media diagnostics (`MF-Q03`).
  - Headless `mf validate [--check-media] [--json]` and `mf inspect [--json]` CLI commands usable directly in CI and by AI agents (`MF-Q04`).

#### M2 — Editing Core, Normalized Render Graph & First WASM/JS Plugin Host (`MF-02`, `MF-04` core)
- **Observable outcomes:**
  - `mf-timeline` crate supporting import, trim, split, reorder, delete, snapping, strict source-bounds invariants, and byte-identical undo/redo (`MF-Q05`).
  - `mf-render-graph` compiler translating timelines into a canonical frame-exact graph, rejecting insufficient crossfade handles with clear diagnostics, and evaluating clip/master volume, mute, and fades deterministically (`MF-Q06`).
  - `mf-plugin` capability-isolated WebAssembly/JS host with bounded memory/fuel and zero host FS/network/process access, proven with two independent animated-title packs requiring zero core edits (`MF-Q07`).

#### M3 — Narrow FFmpeg Adapter & Headless One-Minute MP4 Export (`MF-05`)
- **Observable outcomes:**
  - `mf-media` wrapping `ffprobe` and `ffmpeg` via strict argv arrays (never shell interpolation), emitting queued/rendering/muxing/completed/cancelled/failed states, terminating child processes cleanly on cancel, and finalizing MP4s atomically (`MF-Q08`).
  - Reproducible synthetic CC0 one-minute sample media generator verified offline with `ffprobe` (`MF-Q09`).
  - Automated CI proof rendering the 1-minute sample story end-to-end and asserting output duration, video stream, and audio stream integrity.

---

### Q2 (Months 4–6): Desktop Studio (`v0.1` Release Gate) & Spring Motion (`v0.2`)

**What a user or agent can do at the end of Q2:** Complete the full ratified `v0.1` one-minute story end-to-end `(owner: 2026-12-08-motion-foundry-motion-foundry-first-release-9dbbf4)` — generate a rough cut programmatically with `mf`, open that exact `.mfproj.json` in the native Tauri 2 desktop studio, scrub and play video+audio in sync, export the frame-identical MP4, and recover cleanly when media moves — then advance into `v0.2` with spring/Bezier motion keyframes and studio audio mixing.

#### M4 — Tauri 2 Desktop Shell, Keyboard Timeline & Synchronized Preview (`MF-03`, `MF-06`)
- **Observable outcomes:**
  - Unprivileged Tauri 2 + React + TypeScript + Vite desktop shell communicating exclusively through typed Rust IPC commands (`MF-Q10`).
  - Keyboard-accessible timeline (zoom, scroll, playhead, trim, split, snap, undo/redo) with first-class reduced-motion support.
  - Synchronized video/audio preview driven by `mf-render-graph` that visibly flags any dropped frame or preview slowdown.
  - Complete contributor sample tutorial and pack authoring documentation distinguishing bundled vs. community packs honestly.

#### M5 — Keyframe Motion Engine & Studio Audio Mixer
- **Observable outcomes:**
  - `mf-motion` deterministic integer-tick keyframe & physics curve evaluator (linear, cubic Bezier, damped spring) driving position, scale, rotation, crop, opacity, and plugin parameters (`MF-Q11`).
  - Multi-track audio mixer with voiceover auto-ducking, parametric EQ/compressor presets, peak meters, and integrated LUFS loudness normalization for consistent web/social volume.
  - Declarative `mf edit` CLI command suite enabling scripted and AI-agent timeline mutations with JSON patch previews and undo logs.

---

### Q3 (Months 7–9): Real-Time GPU Compositor, Engineering-Native Tracks & Agent QA (`v0.4`–`v0.6`)

**What a user or agent can do at the end of Q3:** Point Motion Foundry at a Git PR diff, Playwright browser recording, and narration track to produce a 60 fps kinetic launch film automatically — complete with animated code highlights, smart cursor zoom callouts, custom hot-reloaded WASM/JS effects, and automated visual/audio regression lints.

#### M6 — Real-Time GPU Compositor & Agent Visual QA
- **Observable outcomes:**
  - `wgpu`-backed 2D/motion compositor delivering 60 fps 1080p interactive preview across macOS, Linux, and Windows while matching headless software rendering within documented pixel tolerances.
  - `mf snapshot` and automated video QA lints (`mf lint`) extracting boundary frames and detecting unexpected black segments, peak audio clipping, and unintended silence gaps in machine-readable JSON for AI agents (`MF-Q12`).
  - Follow-up M6 QA lints extending `mf lint` with frozen-frame and A/V desync detection.

#### M7 — Engineering-Native Demo Tracks & WASM/JS Plugin SDK
- **Observable outcomes:**
  - Built-in tracks for syntax-highlighted code-diff animations, terminal cast playback, Playwright/browser trace cursor-follow zoom callouts, and vector SVG overlays.
  - Complete Plugin SDK (`mf plugin init / dev / test / bench`) with hot reload, deterministic golden-frame snapshot testing, and automated sandbox capability audits.

---

### Q4 (Months 10–12): Open Studio 1.0 — Multi-Aspect Delivery, Native Speed & Open Pack Ecosystem (`v1.0`)

**What a user or agent can do at the end of Q4:** Replace proprietary video/motion tools and cloud render APIs for short-form product films and automated video pipelines — exporting 16:9, 9:16, and 1:1 masters from a single canonical project at hardware-accelerated speed, with offline caption tracks and community WASM/JS packs installed safely with one command.

#### M8 — Hardware Acceleration, Multi-Aspect Reframing & Nested Compositions
- **Observable outcomes:**
  - Hardware-accelerated decode/encode adapters (VideoToolbox, NVENC, VA-API) paired with a `--deterministic` software parity mode for reproducible CI builds.
  - Constraint-based multi-aspect layouts exporting 16:9, 9:16, and 1:1 cuts from one project without duplicating edits.
  - Compound clips / nested compositions and offline caption tracks (SRT/VTT import, word-level timing animation, zero paid cloud APIs).

#### M9 — Signed Releases & Open Verifiable Pack Catalog (`v1.0`)
- **Observable outcomes:**
  - Signed, reproducible desktop installers and `mf` CLI binaries for macOS, Linux, and Windows with documented FFmpeg licensing compliance per build.
  - Open community pack catalog backed by provenance metadata, license checks, sandbox verification, and compatibility test matrices — never implying unverified endorsement.

## Completion Evidence

A milestone or quest is marked complete only after its acceptance criteria are demonstrated in merged code with passing automated tests and green CI. Plans, benchmarks not run on the candidate revision, and unmerged drafts are never completion evidence.
