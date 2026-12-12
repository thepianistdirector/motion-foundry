# From first assembly to a professional finish

Our ambition is to build the world's best open AI-native professional video editor. A first-time storyteller and a finishing team should share one project, from manual 4K editing to color, compositing, sound and delivery. Compare several editable cuts while work continues. Keep a performance, change the music and reject stale suggestions. Every step must also work without AI.

**Proposed targets from adoption.** The dates and identifiers below preserve the published quarter. This proposal adds demonstrations across existing briefs. The [merged baseline](PROGRESS.md) remains a Rust project library. The [four-second test](docs/first-cut.md) isolates timing. The [one-minute project](fixtures/projects/one-minute-story.valid.json) adds animation, mixing and transitions.

## Approved direction

The owner recorded the following decisions in [AGENTS.md](AGENTS.md#ratified-project-direction) on 8 December 2026.

- **12-month north star:** Become the open-source, local-first video, motion-graphics, and audio studio pairing a native desktop app (`Tauri 2 + Rust + React/TypeScript + FFmpeg`) with a first-class headless CLI engine (`mf`) over one inspectable, git-native JSON/render-graph contract so engineering teams, AI agents, and creators share the exact same projects seamlessly `(owner: 2026-12-08-motion-foundry-motion-foundry-north-star-5bfbdc, 2026-12-08-motion-foundry-motion-foundry-ambition-direct-20d44a)`.
- **Primary users & contributors:** Engineering teams and AI agents automating product demos and release videos from code with an inspectable format, plus open-source Rust, TypeScript, graphics, and media contributors `(owner: 2026-12-08-motion-foundry-motion-foundry-audience-7ff0fd)`.
- **v0.1 release proof (Q2 M4 gate after Q1 headless preview):** End-to-end 1-minute story — import 2 video clips + audio, arrange/trim on timeline, synchronized preview, 1 animated title + 1 crossfade + audio volume/fade controls, export playable MP4 matching preview, and reopen/recover cleanly `(owner: 2026-12-08-motion-foundry-motion-foundry-first-release-9dbbf4)`.
- **Year-1 scope boundaries:** Exclude cloud backends, user accounts, live multiplayer collaboration, and paid AI video/audio generation APIs; **enable sandboxed WebAssembly/JS plugins from day one** with strict capability isolation (zero direct filesystem, network, or process authority) `(owner: 2026-12-08-motion-foundry-motion-foundry-out-of-scope-9e7218)`.

## The destination

These longer-term proposals do not change the approved year-one scope.

**By 2036, finish a feature in the same open editor a beginner uses for a first short.** Audition several AI cuts of hours of footage while an editor continues working. Preserve the chosen performance through grading, compositing, mixing and final delivery. Reproduce an independently judged feature workflow without AI. Compare quality and editor preference against professional alternatives.

**By 2031, move a production between studios and hardware without losing intent.** Reopen a v1 archive and exchange it with two independent tools. Verify source links, edit decisions, effects, timing, color and mix automation. Rebuild offline with archived tools. Have another maintainer exercise migration and recovery.

**By 2029, complete a long-form multicamera production with professional interchange and responsive offline editing.** Hand picture and sound to another studio, reconform proxies and compare the returned master against the approved timeline. Regenerate a multilingual tutorial from a release change and review the affected frames, caption cues and mix.

## The next 3 months

Six intervals run from 8 December 2026 through 1 March 2027. [Tanduna](https://tanduna.com/projects/motion-foundry) shows eight wave groups across three publications. Two groups share W1 and two share W6. We group by date here and keep every [publication and task ID](tanduna/quarter-plan.json).

The following demos guide sequencing. Published quest paths, dependencies, budgets and acceptance checks stay in force. Ripple trims, linked sound, caption tools, automatic recovery and AI inference need separate review. The caller checks the revision before accepting a suggestion. Q66 covers dry runs, batches and history. Optional review examples in the JSON are exercises, never extra merge gates.

### W1 · Find the beat and inspect the source

8-21 December 2026 · Validate the one-minute story. Probe the media, report two missing sources, restore them, undo a trim and sample gain at a known tick. Check the format reference and the media tests in CI.

- [MF-Q04](https://github.com/thepianistdirector/motion-foundry/issues/6) Check any project from the terminal with mf validate and mf inspect
- [MF-Q05](https://github.com/thepianistdirector/motion-foundry/issues/7) Edit timelines exactly, with undo and redo, in the mf-timeline engine
- [MF-Q11](https://github.com/thepianistdirector/motion-foundry/issues/14) Animate titles and sound smoothly with exact keyframe and spring curves (mf-motion)
- [MF-Q61](https://github.com/thepianistdirector/motion-foundry/issues/70) Read any media file's facts safely with mf probe · after Q04
- [MF-Q63](https://github.com/thepianistdirector/motion-foundry/issues/71) Test every change against real video and audio, and check a contributor's machine in one command · after Q61
- [MF-Q68](https://github.com/thepianistdirector/motion-foundry/issues/72) Learn the project format from one reference, real examples and an error catalogue · after Q04

### W2 · Cut without losing sync

22 December 2026 - 4 January 2027 · Import and arrange two shots. Trim at a beat, add a title and a crossfade, lower the music and relink a moved source. Check the saved project.

- [MF-Q62](https://github.com/thepianistdirector/motion-foundry/issues/73) Start a project, import media and reconnect moved files from the terminal · after Q61, Q04
- [MF-Q64](https://github.com/thepianistdirector/motion-foundry/issues/74) Arrange clips from the terminal: place, trim, split, move and delete, with snapping and human time formats · after Q62, Q04, Q05
- [MF-Q65](https://github.com/thepianistdirector/motion-foundry/issues/75) Add titles, crossfades, volume and fades from the terminal · after Q64, Q04

### W3 · Compare three editable cuts

5-18 January 2027 · Compare dry runs of three candidate batches. Apply one, undo it and compare the original bytes. Inspect the render plan and reject an unauthorized plugin operation.

- [MF-Q66](https://github.com/thepianistdirector/motion-foundry/issues/76) Make edits safe for people and agents: dry runs, all-or-nothing batches, undo and redo · after Q64, Q65, Q04
- [MF-Q67](https://github.com/thepianistdirector/motion-foundry/issues/77) See the timeline and the render plan as text with mf inspect --timeline and mf graph · after Q64, Q69, Q04
- [MF-Q69](https://github.com/thepianistdirector/motion-foundry/issues/78) Compile every project into one exact render plan of cuts, crossfades and titles · after Q05
- [MF-Q70](https://github.com/thepianistdirector/motion-foundry/issues/79) Run community plugins in a locked WebAssembly sandbox, proven against hostile plugins

### W4 · Animate a title over the beat

19 January - 1 February 2027 · Inspect two title packs, sample opacity on both sides of the beat and compare the crossfade boundaries. Cancel a picture job and check for a partial file.

- [MF-Q53](https://github.com/thepianistdirector/motion-foundry/issues/60) Animate title settings over time with motion curves · after Q69, Q11
- [MF-Q71](https://github.com/thepianistdirector/motion-foundry/issues/80) Build, check and install plugins: mf plugin check, a template, a guide and tamper detection · after Q70, Q04
- [MF-Q72](https://github.com/thepianistdirector/motion-foundry/issues/81) Ship two animated title styles as plugins: a lower third and a centred headline · after Q70
- [MF-Q73](https://github.com/thepianistdirector/motion-foundry/issues/82) Export the picture exactly with a safe FFmpeg runner that shows progress and cancels cleanly · after Q61, Q69

### W5 · Decode the short

2-15 February 2027 · Decode a four-second MP4. Compare all 120 frames with the plan, check the title at frame 60 and locate the cue at sample 96,000 on both 48 kHz channels. Compare a lossless excerpt with the full render.

- [MF-Q38](https://github.com/thepianistdirector/motion-foundry/issues/44) Draw plugin titles into the rendered video · after Q72, Q69, Q75, Q53
- [MF-Q74](https://github.com/thepianistdirector/motion-foundry/issues/83) Hear the exact mix in every export: volume, mutes and fades from plan to file · after Q67, Q69, Q73, Q04
- [MF-Q75](https://github.com/thepianistdirector/motion-foundry/issues/84) Render a project to a checked, playable MP4 with mf render, with loudness matched for the web · after Q73, Q74, Q04
- [MF-Q76](https://github.com/thepianistdirector/motion-foundry/issues/85) Review changes fast: partial renders, size presets and exact snapshot frames · after Q64, Q75, Q04

### W6 · Recover the approved cut

16 February - 1 March 2027 · Render four stories in CI. Run lint, check a variable-rate recording, verify package checksums and follow the first-video guide. Open a project in the read-only desktop viewer.

- [MF-Q10](https://github.com/thepianistdirector/motion-foundry/issues/12) Open a project in a first desktop window (read-only) · after Q04
- [MF-Q41](https://github.com/thepianistdirector/motion-foundry/issues/47) Catch broken renders automatically with mf lint · after Q75, Q04
- [MF-Q44](https://github.com/thepianistdirector/motion-foundry/issues/50) Write the first-video tutorial · after Q77, Q41, Q67
- [MF-Q59](https://github.com/thepianistdirector/motion-foundry/issues/66) Publish test builds of mf from CI with checksums · after Q77
- [MF-Q77](https://github.com/thepianistdirector/motion-foundry/issues/86) Prove in CI on every change that four sample videos render, repeatably · after Q63, Q66, Q75, Q38, Q76, Q41, Q04
- [MF-Q78](https://github.com/thepianistdirector/motion-foundry/issues/87) Use screen recordings as clips: variable frame rate footage lands on exact frames · after Q62, Q75, Q04

## Engineering milestones and quests

Use the [full briefs](tanduna/quests.json) for tests, exclusions, allowed paths, budgets and commands. Each linked issue is one PR. Check both surfaces for claims and wait for prerequisites to merge even when a publication shows a task as ready. The [contributor guide](CONTRIBUTING.md) explains the checks.

M1 covers the portable contract (MF-01, merged Q01–03). M2 adds editing and the first plugin host (MF-02 and MF-04). M3 adds the headless export (MF-05). M4 brings the desktop and synchronized preview (MF-03 and MF-06), followed by M5 motion and audio, M6 GPU preview and QA, M7 recording tracks and SDK, M8 multi-format delivery and M9 signed packages.

### Points to resolve before implementation

The `review_note` entries in [the queue](tanduna/quests.json) explain these differences. Hold Q65, Q66, Q68 and Q69 for clarification of the published contracts. The proposed wording below preserves the scope and still needs approval before it can replace a conflicting instruction or check.

- **MF-Q10** · Return the same aggregate summary as mf inspect --json. For keyboard navigation, include a separate ordered clip list from the same Rust load in the IPC response. Compare two edits with equal counts and different boundaries.
- **MF-Q64** · Resolve trim and snap together before validating adjacency. Keep the story crossfade. Trimming clip-1 to [10, 1800009) with one tick of end tolerance must give [10, 1800010) in one undo step. Keep the CLI move restriction. Test an audio-only asset on an empty video range to isolate the media-kind error.
- **MF-Q65** · Resolve the missing title input before implementing the CLI. The proposed add-title command uses --text for titles[].text and --param for plugin settings. Compare both with the sample. Only clips support fades in v1. The master supports gain and mute.
- **MF-Q66** · Resolve the history instructions before implementation. Diff the original JSON value against the canonical result. Apply the patch independently to the input, including explicit nulls in optional-nulls.valid.json. Save exact before and after bytes for history. Compare the original bytes after five undos and the edited bytes after five redos. The caller rejects stale suggestions.
- **MF-Q68** · Resolve two published criteria first. The frozen master supports only volume and mute. Use a clip fade-out and separate master gain example if approved. Keep six valid fixtures and both validation checks. Cover every code with an executable example. Use JSON for project errors, a missing file for io and invalid arguments for usage.
- **MF-Q69** · Resolve the range criterion before freezing the golden file. Both sources contribute for all 60,000 ticks from frame 885 through 914. Read outgoing [1770000, 1830000) and incoming [90000, 150000). Each 30,000-tick half describes a handle requirement.
- **MF-Q72** · The published path list includes the root Cargo.lock. Leave it unchanged as required by the pack instructions. Check the diff after building the independent workspaces.
- **MF-Q76** · Keep the listed CLI command. When the export crate exists, also run cargo test -p mf-export to exercise its range renderer.

## How an assistant fits the edit

These proposed operations describe future behavior. Use one local Rust model and one render plan. Give the desktop, embedded assistant, CLI, callable library, API and MCP adapters the same operations. A proposal is data. Only a human-approved write can change the project.

1. `media.index` resolves approved local media and proxies. Pin the project revision and source identities. Share only selected ranges. Protect a performance and its sync sound.
2. `cut.propose` offers several editable alternatives. Let the editor keep working. A suggestion can be wrong even if its timing is valid.
3. `timeline.diff` shows changed source ranges, tracks, gain and timing. If the edit or media changed, reject the stale response and request another. Recheck at acceptance.
4. `preview.render` compares the chosen cut with the original. Keep manual editing, undo, atomic save and recovery available offline. Compare decoded samples and frames after reopen.

Target Codex, Claude Code, Antigravity, T3 Code and other compatible clients. Test each independently. A versioned bundle with Markdown, JSON and editable domain files must work without MCP. Include proxy excerpts only with consent. Treat returned files as untrusted suggestions. Separate read, propose and write permissions.

Default to on-device analysis. Each client keeps its own permitted sign-in. An embedded SDK or hosted app needs a supported provider route and explicit per-request consent for remote data and cost. Never relay consumer tokens, infer an API entitlement, silently fall back or incur hidden charges. Year one excludes accounts, hosted backends, live collaboration and paid generation APIs. Keep the Tauri WebView unprivileged and WASM/JS effects capability-isolated.

## The next 12 months

### Q1 · Dec 2026–Feb 2027 · One timeline from a manual trim to a checked MP4

Build the one-minute story through the CLI. Check an actual four-second export first. Open the story in a read-only desktop viewer.

### Q2 · Mar–May 2027 · Finish the story on desktop

Cut by transcript or keyboard, audition reversible AI edits and recover a one-minute project after interruption.

- For v0.1, import two clips and music. Check synchronized preview and export, animated title, crossfade, volume and fades on Linux, macOS and Windows. Restore a moved source and reopen without timing drift.
- Compare two independent MCP clients using the same local operations. Replay a proposal offline from Markdown, JSON and selected editable ranges. Both routes must reject a changed revision.
- For v0.2, refine keyframes, spring motion, EQ, compression, meters and automatic voice ducking. Compare the envelope with a reference mix.

### Q3 · Jun–Aug 2027 · Finish a demanding multicamera short

Edit 4K originals with proxies. Switch agents midway and finish disconnected with manual controls.

- Conform multicamera angles back to originals. Check color, masks, compositing, motion graphics, multitrack automation and accessible captions at each cut.
- Measure 1080p60 preview on named machines, including p95 scrub latency, memory, dropped frames and input latency during background analysis. Compare GPU and software frames.
- Rebuild one release video from a code diff, capture and narration. Trace highlights and cursor zooms to source events. Detect seeded freezes and sync errors. Reload a pack locally and test its permissions.

### Q4 · Sep–Nov 2027 · Benchmark a professional finish

Run a long-form stress trial and compare the same edit in professional tools. Target v1.0 only after review of fidelity, recovery and packaging.

- Compare decoded preview and export frame by frame at 16:9, 9:16 and 1:1. Check SRT and VTT cues at 360 pixels wide, nested edits and sample alignment across layouts.
- Publish the workload and hardware with results before claiming any advantage. Record novice time to first export, expert task time, sustained playback, peak memory, export speed and voluntary preference. Test the software fallback.
- Ask an independent contributor to add an operation through the SDK and replay it offline. Verify signed installers, rebuilds and FFmpeg licensing on three platforms. Reject a tampered catalog pack.

## How to contribute evidence

Editors can share consented projects and timing critiques. Artists can contribute licensed packs. Audio engineers can supply reference mixes. Accessibility reviewers can test keyboard editing and caption collisions. Developers can profile the shared graph with those same projects. Document provenance before importing footage or community replays.

Only merged work with passing checks and evidence for every criterion counts. A draft, a mockup or an unmeasured target cannot establish a release.
