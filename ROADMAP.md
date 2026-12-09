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

- **Wave 1 (8 to 21 December): check projects and read media files.** Anyone can check a project from a terminal. Reading video and audio file facts, the timeline and the animation curves become tested libraries, and a new contributor can set up in minutes.
- **Wave 2 (22 December to 4 January): start a project and arrange clips.** Anyone can read a media file's facts with `mf probe`, and a person or an AI assistant can start a project, add media, and place, trim, split, move and delete clips, add a title, a crossfade and volume changes with `mf` commands, always getting a valid project back.
- **Wave 3 (5 to 18 January): safe edits and an exact render plan.** Every edit can be previewed, undone or applied as one batch, and every project compiles into one exact plan of picture and sound that `mf graph` prints.
- **Wave 4 (19 January to 1 February): animated titles from safe plugins.** Titles are drawn by add-ons that cannot touch your files, the network or other programs. Two title styles and a guide for add-on authors ship.
- **Wave 5 (2 to 15 February): render a playable MP4.** `mf render` turns a project into a checked MP4 with cuts, crossfades, animated titles and the mixed sound, with size presets, partial renders and loudness control.
- **Wave 6 (16 February to 1 March): proven in CI and ready to try.** Every change renders the one-minute story and three more videos, renders are shown to be repeatable, test builds can be downloaded, a tutorial gets newcomers to a first video, and a first desktop window opens projects.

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

Milestones M1 (portable project contract, `MF-01`), M2 (editing core, render plan and first plugin host, `MF-02`, `MF-04` core) and M3 (FFmpeg adapter and headless one-minute MP4, `MF-05`). The M1 contract (`MF-Q01`..`MF-Q03`) is merged. The quarter is planned as six two-week waves; every quest is in [`tanduna/quests.json`](tanduna/quests.json) and has a GitHub issue. On [Tanduna](https://tanduna.com/projects/motion-foundry), all 57 quests are published: `MF-Q04`, `MF-Q05`, `MF-Q09` and `MF-Q11` in a first Wave 1 plan, and the other 53 in the quarter plan. Their Tanduna task IDs are in [`tanduna/quarter-plan.json`](tanduna/quarter-plan.json).

- **Wave 1 · Dec 8–21: check projects and read media files** (8-21 December 2026). Done when: Anyone can check a project from a terminal; reading video and audio file facts, the timeline and the motion curves exist as tested libraries; and a new contributor can set up in minutes.
  - `MF-Q04` Add headless mf validate and mf inspect CLI commands ([#6](https://github.com/thepianistdirector/motion-foundry/issues/6))
  - `MF-Q05` Implement mf-timeline editing operations and deterministic undo/redo ([#7](https://github.com/thepianistdirector/motion-foundry/issues/7))
  - `MF-Q08` Read video and audio file facts with a safe ffprobe adapter (mf-media) ([#10](https://github.com/thepianistdirector/motion-foundry/issues/10))
  - `MF-Q09` Create deterministic synthetic CC0 sample media generator ([#11](https://github.com/thepianistdirector/motion-foundry/issues/11))
  - `MF-Q11` Implement deterministic keyframe and spring-physics curve evaluator (mf-motion) ([#14](https://github.com/thepianistdirector/motion-foundry/issues/14))
  - `MF-Q13` Find ffmpeg and ffprobe and refuse versions that are too old ([#19](https://github.com/thepianistdirector/motion-foundry/issues/19))
  - `MF-Q15` Start a new project with mf new ([#21](https://github.com/thepianistdirector/motion-foundry/issues/21))
  - `MF-Q17` Install FFmpeg in CI so media tests really run ([#23](https://github.com/thepianistdirector/motion-foundry/issues/23))
  - `MF-Q18` Accept human time formats in every mf command ([#24](https://github.com/thepianistdirector/motion-foundry/issues/24))
  - `MF-Q45` Add example projects that cover every part of the format ([#52](https://github.com/thepianistdirector/motion-foundry/issues/52))
  - `MF-Q46` Explain every mf validate error and how to fix it ([#53](https://github.com/thepianistdirector/motion-foundry/issues/53))
  - `MF-Q47` Check a contributor's machine with one command ([#54](https://github.com/thepianistdirector/motion-foundry/issues/54))
- **Wave 2 · Dec 22–Jan 4: start a project and arrange clips** (22 December 2026 - 4 January 2027). Done when: Anyone can read a media file's facts with mf probe, and a person or an AI agent can start a project, add media, and place, trim, split, move and delete clips, add a title, a crossfade and volume changes with mf commands, always getting a valid project back.
  - `MF-Q14` Show a media file's facts with mf probe ([#20](https://github.com/thepianistdirector/motion-foundry/issues/20))
  - `MF-Q16` Add a media file to a project with mf import ([#22](https://github.com/thepianistdirector/motion-foundry/issues/22))
  - `MF-Q19` Place clips on the timeline with mf edit add-clip ([#25](https://github.com/thepianistdirector/motion-foundry/issues/25))
  - `MF-Q20` Trim and split clips with mf edit ([#26](https://github.com/thepianistdirector/motion-foundry/issues/26))
  - `MF-Q21` Move, reorder and delete clips with mf edit ([#27](https://github.com/thepianistdirector/motion-foundry/issues/27))
  - `MF-Q22` Add titles and crossfades with mf edit ([#28](https://github.com/thepianistdirector/motion-foundry/issues/28))
  - `MF-Q23` Set volume, mute and fades with mf edit ([#29](https://github.com/thepianistdirector/motion-foundry/issues/29))
  - `MF-Q48` See the whole timeline as text with mf inspect --timeline ([#55](https://github.com/thepianistdirector/motion-foundry/issues/55))
  - `MF-Q49` Snap edits to nearby cuts with --snap ([#56](https://github.com/thepianistdirector/motion-foundry/issues/56))
- **Wave 3 · Jan 5–18: safe edits and an exact render plan** (5-18 January 2027). Done when: Every edit can be previewed, undone or applied as one batch, and every project compiles into one exact plan of picture and sound that mf graph prints.
  - `MF-Q06` Compile a project into an exact video render plan (mf-render-graph) ([#8](https://github.com/thepianistdirector/motion-foundry/issues/8))
  - `MF-Q24` Preview every edit before saving with --dry-run ([#30](https://github.com/thepianistdirector/motion-foundry/issues/30))
  - `MF-Q25` Compute the exact audio mix at any moment ([#31](https://github.com/thepianistdirector/motion-foundry/issues/31))
  - `MF-Q26` Place animated titles in the render plan ([#32](https://github.com/thepianistdirector/motion-foundry/issues/32))
  - `MF-Q27` Print the render plan with mf graph ([#33](https://github.com/thepianistdirector/motion-foundry/issues/33))
  - `MF-Q28` Lock the one-minute story's render plan with a golden file ([#34](https://github.com/thepianistdirector/motion-foundry/issues/34))
  - `MF-Q50` Undo and redo saved edits with mf undo and mf redo ([#57](https://github.com/thepianistdirector/motion-foundry/issues/57))
  - `MF-Q51` Apply many edits at once with mf edit batch ([#58](https://github.com/thepianistdirector/motion-foundry/issues/58))
  - `MF-Q52` Write the project format reference from the schema ([#59](https://github.com/thepianistdirector/motion-foundry/issues/59))
- **Wave 4 · Jan 19–Feb 1: animated titles from safe plugins** (19 January - 1 February 2027). Done when: Animated titles are drawn by sandboxed plugins with no access to files, the network or other programs; two title styles and a plugin author's guide ship.
  - `MF-Q07` Run WebAssembly plugins in a locked sandbox (mf-plugin host) ([#9](https://github.com/thepianistdirector/motion-foundry/issues/9))
  - `MF-Q29` Describe each plugin with a checked manifest ([#35](https://github.com/thepianistdirector/motion-foundry/issues/35))
  - `MF-Q30` Prove hostile plugins are stopped ([#36](https://github.com/thepianistdirector/motion-foundry/issues/36))
  - `MF-Q31` Ship the first animated title plugin: lower third ([#37](https://github.com/thepianistdirector/motion-foundry/issues/37))
  - `MF-Q32` Ship a second title plugin without touching the engine ([#38](https://github.com/thepianistdirector/motion-foundry/issues/38))
  - `MF-Q33` Check a plugin before using it with mf plugin check ([#39](https://github.com/thepianistdirector/motion-foundry/issues/39))
  - `MF-Q53` Animate title settings over time with motion curves ([#60](https://github.com/thepianistdirector/motion-foundry/issues/60))
  - `MF-Q54` Write the plugin author's guide ([#61](https://github.com/thepianistdirector/motion-foundry/issues/61))
  - `MF-Q55` Find installed plugins and refuse altered ones ([#62](https://github.com/thepianistdirector/motion-foundry/issues/62))
- **Wave 5 · Feb 2–15: render a playable MP4** (2-15 February 2027). Done when: mf render turns a project into a checked, playable MP4 with cuts, crossfades, animated titles and the audio mix, with size presets, partial renders and loudness control.
  - `MF-Q34` Run FFmpeg safely with progress and clean cancellation ([#40](https://github.com/thepianistdirector/motion-foundry/issues/40))
  - `MF-Q35` Turn the video render plan into an exact FFmpeg filter graph ([#41](https://github.com/thepianistdirector/motion-foundry/issues/41))
  - `MF-Q36` Turn the audio mix into FFmpeg audio filters ([#42](https://github.com/thepianistdirector/motion-foundry/issues/42))
  - `MF-Q37` Render a project to MP4 with mf render ([#43](https://github.com/thepianistdirector/motion-foundry/issues/43))
  - `MF-Q38` Draw plugin titles into the rendered video ([#44](https://github.com/thepianistdirector/motion-foundry/issues/44))
  - `MF-Q39` Check every render before calling it done ([#45](https://github.com/thepianistdirector/motion-foundry/issues/45))
  - `MF-Q56` Render only part of a project with --from and --to ([#63](https://github.com/thepianistdirector/motion-foundry/issues/63))
  - `MF-Q57` Export for common screens with render presets ([#64](https://github.com/thepianistdirector/motion-foundry/issues/64))
  - `MF-Q58` Measure and match loudness for web video ([#65](https://github.com/thepianistdirector/motion-foundry/issues/65))
- **Wave 6 · Feb 16–Mar 1: proven in CI and ready to try** (16 February - 1 March 2027). Done when: CI renders the one-minute story and three more videos on every change, renders are repeatable and checked, test builds can be downloaded, a tutorial gets newcomers to a first video, and a first desktop window opens projects.
  - `MF-Q10` Open a project in a first desktop window (read-only) ([#12](https://github.com/thepianistdirector/motion-foundry/issues/12))
  - `MF-Q12` Grab exact frames from a render with mf snapshot ([#15](https://github.com/thepianistdirector/motion-foundry/issues/15))
  - `MF-Q40` Render the one-minute story in CI on every change ([#46](https://github.com/thepianistdirector/motion-foundry/issues/46))
  - `MF-Q41` Catch broken renders automatically with mf lint ([#47](https://github.com/thepianistdirector/motion-foundry/issues/47))
  - `MF-Q42` Reconnect moved media with mf relink ([#48](https://github.com/thepianistdirector/motion-foundry/issues/48))
  - `MF-Q43` Prove that rendering twice gives the same video ([#49](https://github.com/thepianistdirector/motion-foundry/issues/49))
  - `MF-Q44` Write the first-video tutorial ([#50](https://github.com/thepianistdirector/motion-foundry/issues/50))
  - `MF-Q59` Publish test builds of mf from CI with checksums ([#66](https://github.com/thepianistdirector/motion-foundry/issues/66))
  - `MF-Q60` Render three more sample stories in CI ([#67](https://github.com/thepianistdirector/motion-foundry/issues/67))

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
  - `mf edit` grows keyframe and motion commands on top of the Q1 editing commands (`MF-Q19`..`MF-Q24`).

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
