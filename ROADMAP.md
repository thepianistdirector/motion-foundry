# From first assembly to a professional finish

Our ambition is to build the world's best open AI-native professional video editor. A first-time storyteller and a finishing team should share one project, from manual 4K editing to color, compositing, sound and delivery. Compare several editable cuts while work continues. Keep a performance, change the music and reject stale suggestions. Every step must also work without AI.

**Proposed targets from adoption.** The dates and identifiers below preserve the published quarter. This proposal adds demonstrations across existing briefs. The [merged baseline](PROGRESS.md) remains a Rust project library. The [four-second test](docs/first-cut.md) isolates timing. The [one-minute project](fixtures/projects/one-minute-story.valid.json) adds animation, mixing and transitions.

## The destination

**By 2036, finish a feature in the same open editor a beginner uses for a first short.** Audition several AI cuts of hours of footage while an editor continues working. Preserve the chosen performance through grading, compositing, mixing and final delivery. Reproduce an independently judged feature workflow without AI. Compare quality and editor preference against professional alternatives.

**By 2031, move a production between studios and hardware without losing intent.** Reopen a v1 archive and exchange it with two independent tools. Verify source links, edit decisions, effects, timing, color and mix automation. Rebuild offline with archived tools. Have another maintainer exercise migration and recovery.

**By 2029, complete a long-form multicamera production with professional interchange and responsive offline editing.** Hand picture and sound to another studio, reconform proxies and compare the returned master against the approved timeline. Regenerate a multilingual tutorial from a release change and review the affected frames, caption cues and mix.

## The next 3 months

Six intervals run from 8 December 2026 through 1 March 2027. [Tanduna](https://tanduna.com/projects/motion-foundry) shows eight wave groups across three publications. Two groups share W1 and two share W6. We group by date here and keep every [publication and task ID](tanduna/quarter-plan.json).

The following demos guide sequencing. Published quest paths, dependencies, budgets and acceptance checks stay in force. Additional work such as ripple editing and AI inference needs its own reviewed brief. Optional review examples in the JSON are exercises, never extra merge gates.

### W1 · Find the beat and inspect the source

8-21 December 2026 · Index local clips and sound. Remove two test inputs, report both paths and restore them. Check a motion curve and an undoable trim. Share only the selected cut timing with an assistant.

- [MF-Q04](https://github.com/thepianistdirector/motion-foundry/issues/6) Check any project from the terminal with mf validate and mf inspect
- [MF-Q05](https://github.com/thepianistdirector/motion-foundry/issues/7) Edit timelines exactly, with undo and redo, in the mf-timeline engine
- [MF-Q11](https://github.com/thepianistdirector/motion-foundry/issues/14) Animate titles and sound smoothly with exact keyframe and spring curves (mf-motion)
- [MF-Q61](https://github.com/thepianistdirector/motion-foundry/issues/70) Read any media file's facts safely with mf probe · after Q04
- [MF-Q63](https://github.com/thepianistdirector/motion-foundry/issues/71) Test every change against real video and audio, and check a contributor's machine in one command · after Q61
- [MF-Q68](https://github.com/thepianistdirector/motion-foundry/issues/72) Learn the project format from one reference, real examples and an error catalogue · after Q04

### W2 · Cut without losing sync

22 December 2026 - 4 January 2027 · Import two shots, ripple a trim and check the linked audio. Compare a suggested cut at frame 59 with a manual cut at 60. Add a caption, lower the bed and relink a moved source.

- [MF-Q62](https://github.com/thepianistdirector/motion-foundry/issues/73) Start a project, import media and reconnect moved files from the terminal · after Q61, Q04
- [MF-Q64](https://github.com/thepianistdirector/motion-foundry/issues/74) Arrange clips from the terminal: place, trim, split, move and delete, with snapping and human time formats · after Q62, Q04, Q05
- [MF-Q65](https://github.com/thepianistdirector/motion-foundry/issues/75) Add titles, crossfades, volume and fades from the terminal · after Q64, Q04

### W3 · Compare three editable cuts

5-18 January 2027 · Dry-run competing suggestions, edit by hand while they run and reject the stale result. Accept one fresh diff, undo it and compare saved bytes. Inspect the plan and reject a plugin requesting file access.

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

2-15 February 2027 · Play the MP4 and inspect all 120 frames for dropped, repeated or misplaced shots and captions. Measure the beat on both channels. Compare a lossless excerpt against the full plan.

- [MF-Q38](https://github.com/thepianistdirector/motion-foundry/issues/44) Draw plugin titles into the rendered video · after Q72, Q69, Q75, Q53
- [MF-Q74](https://github.com/thepianistdirector/motion-foundry/issues/83) Hear the exact mix in every export: volume, mutes and fades from plan to file · after Q67, Q69, Q73, Q04
- [MF-Q75](https://github.com/thepianistdirector/motion-foundry/issues/84) Render a project to a checked, playable MP4 with mf render, with loudness matched for the web · after Q73, Q74, Q04
- [MF-Q76](https://github.com/thepianistdirector/motion-foundry/issues/85) Review changes fast: partial renders, size presets and exact snapshot frames · after Q64, Q75, Q04

### W6 · Recover the approved cut

16 February - 1 March 2027 · Interrupt a save, reopen and compare the chosen performance, timing and mix. Rebuild four stories in CI, check a variable-rate flash and beep, verify package checksums and inspect the edit in a read-only desktop window.

- [MF-Q10](https://github.com/thepianistdirector/motion-foundry/issues/12) Open a project in a first desktop window (read-only) · after Q04
- [MF-Q41](https://github.com/thepianistdirector/motion-foundry/issues/47) Catch broken renders automatically with mf lint · after Q75, Q04
- [MF-Q44](https://github.com/thepianistdirector/motion-foundry/issues/50) Write the first-video tutorial · after Q77, Q41, Q67
- [MF-Q59](https://github.com/thepianistdirector/motion-foundry/issues/66) Publish test builds of mf from CI with checksums · after Q77
- [MF-Q77](https://github.com/thepianistdirector/motion-foundry/issues/86) Prove in CI on every change that four sample videos render, repeatably · after Q63, Q66, Q75, Q38, Q76, Q41, Q04
- [MF-Q78](https://github.com/thepianistdirector/motion-foundry/issues/87) Use screen recordings as clips: variable frame rate footage lands on exact frames · after Q62, Q75, Q04

## Engineering milestones and quests

Use the [full briefs](tanduna/quests.json) for tests, exclusions, allowed paths, budgets and commands. Each linked issue is one PR. Check both surfaces for claims and wait for prerequisites to merge even when a publication shows a task as ready. The [contributor guide](CONTRIBUTING.md) explains the checks.

M1 covers the portable contract (MF-01, merged Q01–03). M2 adds editing and the first plugin host (MF-02 and MF-04). M3 adds the headless export (MF-05). M4 brings the desktop and synchronized preview (MF-03 and MF-06), followed by M5 motion and audio, M6 GPU preview and QA, M7 recording tracks and SDK, M8 multi-format delivery and M9 signed packages.

## How an assistant fits the edit

Use one local Rust model and one render plan. Give the desktop, embedded assistant, CLI, callable library, API and MCP adapters the same operations. A proposal is data. Only a human-approved write can change the project.

1. `media.index` resolves approved local media and proxies. Pin the project revision and source identities. Share only selected ranges. Protect a performance and its sync sound.
2. `cut.propose` offers several editable alternatives. Let the editor keep working. A suggestion can be wrong even if its timing is valid.
3. `timeline.diff` shows changed source ranges, tracks, gain and timing. If the edit or media changed, reject the stale response and request another. Recheck at acceptance.
4. `preview.render` compares the chosen cut with the original. Keep manual editing, undo, atomic save and recovery available offline. Compare decoded samples and frames after reopen.

Target Codex, Claude Code, Antigravity, T3 Code and other compatible clients. Test each independently. A versioned bundle with Markdown, JSON and editable domain files must work without MCP. Include proxy excerpts only with consent. Treat returned files as untrusted suggestions. Separate read, propose and write permissions.

Default to on-device analysis. Each client keeps its own permitted sign-in. An embedded SDK or hosted app needs a supported provider route and explicit per-request consent for remote data and cost. Never relay consumer tokens, infer an API entitlement, silently fall back or incur hidden charges. Year one excludes accounts, hosted backends, live collaboration and paid generation APIs. Keep the Tauri WebView unprivileged and WASM/JS effects capability-isolated.

## The next 12 months

### Q1 · Dec 2026–Feb 2027 · One timeline from a manual trim to a checked MP4

Build the one-minute story headlessly. Target fast local preview from the same edit model in the CLI and a read-only desktop prototype. Prove a wrong suggestion cannot replace a human cut.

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
