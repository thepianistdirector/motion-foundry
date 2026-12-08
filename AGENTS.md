# AGENTS.md

These instructions apply to the whole repository.

## Ratified Project Direction

Recorded owner decisions on 2026-12-08:

- **12-month north star:** Local-first desktop studio (`Tauri 2 + Rust + React/TypeScript + FFmpeg`) **and** first-class headless CLI engine (`mf`) over one portable, inspectable JSON/render-graph project contract `(owner: 2026-12-08-motion-foundry-motion-foundry-north-star-5bfbdc)`.
- **Primary users & contributors:** Engineering teams and AI agents automating product demos and videos from code with an inspectable format `(owner: 2026-12-08-motion-foundry-motion-foundry-audience-7ff0fd)`.
- **v0.1 release proof:** End-to-end 1-minute story — import 2 video clips + audio, arrange/trim on timeline, synchronized preview, 1 animated title + 1 crossfade + audio volume/fade controls, export playable MP4 matching preview, and reopen/recover cleanly `(owner: 2026-12-08-motion-foundry-motion-foundry-first-release-9dbbf4)`.
- **Year-1 scope boundaries:** Exclude cloud backends, live collaboration, and paid AI video/audio generation; **enable sandboxed WebAssembly/JS plugins from the start** with strict capability isolation (no direct filesystem, network, or process access) `(owner: 2026-12-08-motion-foundry-motion-foundry-out-of-scope-9e7218)`.

## Working Rules

- Keep status honest: never claim a feature, milestone, or release exists until merged code and passing CI verify it. Check [PROGRESS.md](PROGRESS.md) before assuming what is implemented.
- Work from a scoped GitHub issue or Tanduna quest (`tanduna/quests.json`) with explicit acceptance criteria, writable paths, and validation commands.
- Preserve roadmap milestone order and historical task IDs (`MF-01`..`MF-06`). Propose plan changes explicitly rather than silently rewriting them.
- Preserve core editor invariants: rational integer timebase as timing authority, normalized render graph shared by preview and export, unprivileged WebView UI, capability-isolated WASM/JS plugin sandbox, strict argv process execution (no shell interpolation), clean cancellation, and atomic file writes.
- Keep PRs focused, small, and test-first (failing check before fix/feature). Preserve unrelated contributor work.
- Record only checks actually run and outcomes actually observed.
- Never place credentials, private prompts, user data, local filesystem paths, or unrelated repository content in source, tests, fixtures, or reports.
- Write repository code, docs, and commit messages in English.
- All new documentation and source code use `AGPL-3.0-only`. Third-party code, plugins, fonts, and sample media require documented provenance and compatible licenses before inclusion.
