# Motion Foundry Roadmap

Motion Foundry is building a free, open video studio for short videos such as product demos, release announcements and explainers. The goal: edit a video by hand in a desktop app, or describe it in a plain text file and let a script or an AI assistant build and render it, with both working on the very same project. Everything will run on your own computer: no account, no upload, no per-minute rendering bill.

This page has two parts. The first says, in plain words, what you will be able to do and when. The second lists the engineering milestones and the quests that deliver them. Something counts as done only when merged code and passing CI show it; see [PROGRESS.md](PROGRESS.md) for the current state.

![Code-like lines flow into a timeline of coloured clips and a sound wave, ending in a finished film frame.](docs/assets/tanduna/cover.png)

*Illustration, not a screenshot. See [docs/assets/tanduna/IMAGES.md](docs/assets/tanduna/IMAGES.md).*

## What changes for you

Making a one-minute video about your software today usually means hours in a paid editing app, dragging clips and animations by hand, and doing it all again when the product changes. Motion Foundry is being built to make a video something you can rebuild. The whole edit will live in a small text file that you keep next to your code, compare between versions and change with a command. When the product changes, you will change a line and render again, and get the same video every time.

The same file will open in a desktop editor, so a person can still fine-tune timing, animation and sound by eye. A script or an AI assistant will make the first cut and a person will finish it, without exporting and re-importing anything.

Effects and animated titles will come as small add-ons that run in a sandbox with no direct access to your files, your network or your other programs.

## The next 3 months

The quarter runs in six two-week waves, from 8 December 2026 to 1 March 2027.

- **Wave 1 (8 to 21 December): read media and check projects.** Anyone can check a project and read a media file's exact facts from a terminal, every part of the project format has an example and a reference, and every change is tested against real video and audio.
- **Wave 2 (22 December to 4 January): build a video from the terminal.** A person or an AI assistant can start a project, import media, arrange clips, and add a title, a crossfade and sound levels with `mf` commands, always getting a valid project back.
- **Wave 3 (5 to 18 January): safe edits, an exact render plan and a plugin sandbox.** Every edit can be previewed, batched and undone, every project compiles into one exact plan that `mf graph` prints, and add-ons run in a sandbox proven against hostile code.
- **Wave 4 (19 January to 1 February): animated titles and exact picture export.** Two animated title styles ship as checked add-ons, title settings animate along curves, and the plan becomes an exact picture export that can be cancelled cleanly.
- **Wave 5 (2 to 15 February): render a playable MP4.** `mf render` turns a project into a checked MP4 with cuts, crossfades, animated titles and the exact sound mix, with loudness matching, partial renders, size presets and snapshot frames.
- **Wave 6 (16 February to 1 March): proven in CI and ready to try.** Every change renders four sample videos repeatably, broken renders and screen recordings are handled, test builds can be downloaded, a tutorial gets newcomers to a first video, and a first desktop window opens projects.

At the end of these three months, a person or an AI assistant can build and render a one-minute video entirely from the command line.

## The next 12 months

**Quarter 1 (December to February): videos from the command line.** At the end, anyone can build a one-minute video with two clips, music, an animated title and a crossfade from a few commands, and render it to MP4 on their own computer or in automated checks. Today none of that is possible.

**Quarter 2 (March to May): the desktop studio.** At the end, you can open the same project in a desktop app on macOS, Linux or Windows, play it with sound in sync, edit on a timeline with keyboard or mouse, add smooth spring and curve animations, mix voice and music with automatic ducking, and export a video identical to what you saw. Version 0.1 is the first full release in Quarter 2. Spring animation and automatic ducking follow in 0.2, and version 1.0 follows in Quarter 4.

**Quarter 3 (June to August): videos made from your software.** At the end, you can turn a code change, a screen or terminal recording and a voice-over into a launch video automatically, with animated code highlights and zooms that follow the cursor, a live preview that keeps up at 60 frames per second, and checks that catch a broken video before anyone watches it. Add-on authors get a kit to build, test and share effects.

**Quarter 4 (September to November): version 1.0.** At the end, one project exports wide, vertical and square versions without re-editing, renders fast on your graphics hardware, adds captions without any paid service, installs from signed downloads, and offers a catalogue of community add-ons that are checked before you install them.

## In 3 years

By the end of 2029, Motion Foundry is how open-source projects and software teams make their videos. Every release can come with its own demo, changelog video and tutorials, rebuilt automatically from the code and its recordings, reviewed in the same pull request as the code, and captioned in many languages. AI assistants use it as their video tool: they make a first cut, check their own output frame by frame and by ear, fix it, and hand a person a project they can open and polish. A catalogue of hundreds of titles, transitions and visual styles lets anyone remix a look. Courses, documentation sites and small studios use the desktop editor instead of paid tools, and their projects stay readable because the format is open and written down.

## In 5 years

By 2031, a video is as easy to keep up to date as a page of text. A product's videos change when the product changes, in every language and every screen shape, without anyone re-editing them by hand. Teachers, non-profits and small businesses make professional videos on ordinary laptops with no subscription and without uploading their footage anywhere. The project format is a documented, shared standard that other editors and tools read and write, so nobody's work is locked into one program, and a video made today still opens and renders the same way years later. Motion Foundry is a healthy open-source commons with many maintainers and contributors around the world.

## Direction and boundaries

The direction above follows the owner's recorded decisions `(owner: 2026-12-08-motion-foundry-motion-foundry-north-star-5bfbdc, 2026-12-08-motion-foundry-motion-foundry-audience-7ff0fd, 2026-12-08-motion-foundry-motion-foundry-ambition-direct-20d44a, 2026-12-08-motion-foundry-motion-foundry-first-release-9dbbf4)`.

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

## Engineering milestones and quests

Historical task IDs (`MF-01` through `MF-06`) from the initial outline stay in parentheses so earlier references remain traceable. Headless command-line export comes before the desktop shell, because the first users are engineering teams and AI agents `(owner: 2026-12-08-motion-foundry-motion-foundry-north-star-5bfbdc, 2026-12-08-motion-foundry-motion-foundry-audience-7ff0fd)`.

### Q1 (Months 1–3): Headless core and command-line render (`v0.1-alpha`)

Milestones M1 (portable project contract, `MF-01`), M2 (editing core, render plan and first plugin host, `MF-02`, `MF-04` core) and M3 (FFmpeg adapter and headless one-minute MP4, `MF-05`). The M1 contract (`MF-Q01`..`MF-Q03`) is merged. The quarter is planned as six two-week waves of 27 open quests; every quest is in [`tanduna/quests.json`](tanduna/quests.json) and has a GitHub issue. On 9 December 2026 the quarter was re-planned into fewer, bigger quests that each deliver something a user can do: on [Tanduna](https://tanduna.com/projects/motion-foundry), 23 quests are published in the re-planned quarter plan, and `MF-Q04`, `MF-Q05`, `MF-Q10` and `MF-Q11` stay in their earlier plans. The 48 quests the merged ones replace are marked `superseded` in `tanduna/quests.json` and show "Moved to" on Tanduna. Tanduna task IDs are in [`tanduna/quarter-plan.json`](tanduna/quarter-plan.json).

- **Wave 1 · Dec 8–21: read media and check projects** (8-21 December 2026). Done when: Media files are read safely and exactly, every format feature has an example and a reference, and CI tests against real video and audio.
  - `MF-Q04` Check any project from the terminal with mf validate and mf inspect ([#6](https://github.com/thepianistdirector/motion-foundry/issues/6))
  - `MF-Q05` Edit timelines exactly, with undo and redo, in the mf-timeline engine ([#7](https://github.com/thepianistdirector/motion-foundry/issues/7))
  - `MF-Q11` Animate titles and sound smoothly with exact keyframe and spring curves (mf-motion) ([#14](https://github.com/thepianistdirector/motion-foundry/issues/14))
  - `MF-Q61` Read any media file's facts safely with mf probe ([#70](https://github.com/thepianistdirector/motion-foundry/issues/70))
  - `MF-Q63` Test every change against real video and audio, and check a contributor's machine in one command ([#71](https://github.com/thepianistdirector/motion-foundry/issues/71))
  - `MF-Q68` Learn the project format from one reference, real examples and an error catalogue ([#72](https://github.com/thepianistdirector/motion-foundry/issues/72))
- **Wave 2 · Dec 22–Jan 4: build a video from the terminal** (22 December 2026 - 4 January 2027). Done when: A person or an AI agent can start a project, import media, arrange clips, and add titles, crossfades and sound levels with mf commands, always getting a valid project back.
  - `MF-Q62` Start a project, import media and reconnect moved files from the terminal ([#73](https://github.com/thepianistdirector/motion-foundry/issues/73))
  - `MF-Q64` Arrange clips from the terminal: place, trim, split, move and delete, with snapping and human time formats ([#74](https://github.com/thepianistdirector/motion-foundry/issues/74))
  - `MF-Q65` Add titles, crossfades, volume and fades from the terminal ([#75](https://github.com/thepianistdirector/motion-foundry/issues/75))
- **Wave 3 · Jan 5–18: safe edits, an exact render plan and a plugin sandbox** (5-18 January 2027). Done when: Every edit can be previewed, batched and undone; every project compiles into one exact render plan you can read; and plugins run in a sandbox proven against hostile code.
  - `MF-Q66` Make edits safe for people and agents: dry runs, all-or-nothing batches, undo and redo ([#76](https://github.com/thepianistdirector/motion-foundry/issues/76))
  - `MF-Q67` See the timeline and the render plan as text with mf inspect --timeline and mf graph ([#77](https://github.com/thepianistdirector/motion-foundry/issues/77))
  - `MF-Q69` Compile every project into one exact render plan of cuts, crossfades and titles ([#78](https://github.com/thepianistdirector/motion-foundry/issues/78))
  - `MF-Q70` Run community plugins in a locked WebAssembly sandbox, proven against hostile plugins ([#79](https://github.com/thepianistdirector/motion-foundry/issues/79))
- **Wave 4 · Jan 19–Feb 1: animated titles and exact picture export** (19 January - 1 February 2027). Done when: Two animated title styles ship as checked plugins, title settings animate along curves, and the render plan becomes an exact FFmpeg picture export that can be cancelled cleanly.
  - `MF-Q53` Animate title settings over time with motion curves ([#60](https://github.com/thepianistdirector/motion-foundry/issues/60))
  - `MF-Q71` Build, check and install plugins: mf plugin check, a template, a guide and tamper detection ([#80](https://github.com/thepianistdirector/motion-foundry/issues/80))
  - `MF-Q72` Ship two animated title styles as plugins: a lower third and a centred headline ([#81](https://github.com/thepianistdirector/motion-foundry/issues/81))
  - `MF-Q73` Export the picture exactly with a safe FFmpeg runner that shows progress and cancels cleanly ([#82](https://github.com/thepianistdirector/motion-foundry/issues/82))
- **Wave 5 · Feb 2–15: render a playable MP4** (2-15 February 2027). Done when: mf render turns a project into a checked MP4 with cuts, crossfades, animated titles and the exact sound mix, with partial renders, presets and snapshot frames for fast review.
  - `MF-Q38` Draw plugin titles into the rendered video ([#44](https://github.com/thepianistdirector/motion-foundry/issues/44))
  - `MF-Q74` Hear the exact mix in every export: volume, mutes and fades from plan to file ([#83](https://github.com/thepianistdirector/motion-foundry/issues/83))
  - `MF-Q75` Render a project to a checked, playable MP4 with mf render, with loudness matched for the web ([#84](https://github.com/thepianistdirector/motion-foundry/issues/84))
  - `MF-Q76` Review changes fast: partial renders, size presets and exact snapshot frames ([#85](https://github.com/thepianistdirector/motion-foundry/issues/85))
- **Wave 6 · Feb 16–Mar 1: proven in CI and ready to try** (16 February - 1 March 2027). Done when: CI renders four stories repeatably on every change, broken renders and screen recordings are handled, test builds can be downloaded, and a tutorial gets newcomers to a first video.
  - `MF-Q10` Open a project in a first desktop window (read-only) ([#12](https://github.com/thepianistdirector/motion-foundry/issues/12))
  - `MF-Q41` Catch broken renders automatically with mf lint ([#47](https://github.com/thepianistdirector/motion-foundry/issues/47))
  - `MF-Q44` Write the first-video tutorial ([#50](https://github.com/thepianistdirector/motion-foundry/issues/50))
  - `MF-Q59` Publish test builds of mf from CI with checksums ([#66](https://github.com/thepianistdirector/motion-foundry/issues/66))
  - `MF-Q77` Prove in CI on every change that four sample videos render, repeatably ([#86](https://github.com/thepianistdirector/motion-foundry/issues/86))
  - `MF-Q78` Use screen recordings as clips: variable frame rate footage lands on exact frames ([#87](https://github.com/thepianistdirector/motion-foundry/issues/87))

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
  - `mf-motion` keyframe and spring curves (library built in Q1 wave 1, `MF-Q11`) wired into titles, transforms, crop, opacity, audio gain and plugin parameters.
  - Multi-track audio mixer with voiceover auto-ducking, parametric EQ/compressor presets, peak meters, and integrated LUFS loudness normalization for consistent web/social volume.
  - `mf edit` grows keyframe and motion commands on top of the Q1 editing commands (`MF-Q64`..`MF-Q66`).

---

### Q3 (Months 7–9): Real-Time GPU Compositor, Engineering-Native Tracks & Agent QA (`v0.4`–`v0.6`)

**What a user or agent can do at the end of Q3:** Point Motion Foundry at a Git PR diff, Playwright browser recording, and narration track to produce a 60 fps kinetic launch film automatically — complete with animated code highlights, smart cursor zoom callouts, custom hot-reloaded WASM/JS effects, and automated visual/audio regression lints.

#### M6 — Real-Time GPU Compositor & Agent Visual QA
- **Observable outcomes:**
  - `wgpu`-backed 2D/motion compositor delivering 60 fps 1080p interactive preview across macOS, Linux, and Windows while matching headless software rendering within documented pixel tolerances.
  - `mf lint` (first version in Q1, `MF-Q41`) extended with frozen-frame and A/V desync detection.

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
