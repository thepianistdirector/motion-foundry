# A demo you can rebuild

Change a recording once. The timeline, saved project and decoded export should agree on which frame appears and when the beat lands. The [four-second example](docs/first-cut.md) defines the first check. The [one-minute project](fixtures/projects/one-minute-story.valid.json) adds a crossfade and an animated title.

**These are targets.** See [merged work](PROGRESS.md) for what runs. We plan local Rust and FFmpeg tools, a Tauri 2 studio with React and TypeScript, and capability-isolated WASM/JS effects. No cloud backend, accounts, live collaboration or paid generation APIs in year one.

## The next 3 months

Six intervals run from 8 December 2026 through 1 March 2027. [Tanduna](https://tanduna.com/projects/motion-foundry) shows eight wave groups across three publications. Two groups share W1 and two share W6. We group by date here and keep every [publication and task ID](tanduna/quarter-plan.json).

### W1 · Check the source before cutting

8-21 December 2026 · Inspect the story, remove two generated inputs and list both missing paths. Restore them, probe their lengths and undo a test split. Check a motion curve at its endpoints.

- [MF-Q04](https://github.com/thepianistdirector/motion-foundry/issues/6) Check any project from the terminal with mf validate and mf inspect
- [MF-Q05](https://github.com/thepianistdirector/motion-foundry/issues/7) Edit timelines exactly, with undo and redo, in the mf-timeline engine
- [MF-Q11](https://github.com/thepianistdirector/motion-foundry/issues/14) Animate titles and sound smoothly with exact keyframe and spring curves (mf-motion)
- [MF-Q61](https://github.com/thepianistdirector/motion-foundry/issues/70) Read any media file's facts safely with mf probe · after Q04
- [MF-Q63](https://github.com/thepianistdirector/motion-foundry/issues/71) Test every change against real video and audio, and check a contributor's machine in one command · after Q61
- [MF-Q68](https://github.com/thepianistdirector/motion-foundry/issues/72) Learn the project format from one reference, real examples and an error catalogue · after Q04

### W2 · Make the first cut

22 December 2026 - 4 January 2027 · Import two shots and a beat. Cut at frame 60, set a short caption and lower the bed. Reopen the file and inspect the same positions. Relink a moved shot.

- [MF-Q62](https://github.com/thepianistdirector/motion-foundry/issues/73) Start a project, import media and reconnect moved files from the terminal · after Q61, Q04
- [MF-Q64](https://github.com/thepianistdirector/motion-foundry/issues/74) Arrange clips from the terminal: place, trim, split, move and delete, with snapping and human time formats · after Q62, Q04, Q05
- [MF-Q65](https://github.com/thepianistdirector/motion-foundry/issues/75) Add titles, crossfades, volume and fades from the terminal · after Q64, Q04

### W3 · Undo a mistake and inspect the plan

5-18 January 2027 · Dry-run a batch, undo a bad trim and compare saved bytes. Check the title window and cut in the graph. Reject a plugin that requests filesystem access.

- [MF-Q66](https://github.com/thepianistdirector/motion-foundry/issues/76) Make edits safe for people and agents: dry runs, all-or-nothing batches, undo and redo · after Q64, Q65, Q04
- [MF-Q67](https://github.com/thepianistdirector/motion-foundry/issues/77) See the timeline and the render plan as text with mf inspect --timeline and mf graph · after Q64, Q69, Q04
- [MF-Q69](https://github.com/thepianistdirector/motion-foundry/issues/78) Compile every project into one exact render plan of cuts, crossfades and titles · after Q05
- [MF-Q70](https://github.com/thepianistdirector/motion-foundry/issues/79) Run community plugins in a locked WebAssembly sandbox, proven against hostile plugins

### W4 · See the transition

19 January - 1 February 2027 · Check the two title packs in isolation. Compare the picture before, inside and after the crossfade, then cancel a second job without leaving a final file.

- [MF-Q53](https://github.com/thepianistdirector/motion-foundry/issues/60) Animate title settings over time with motion curves · after Q69, Q11
- [MF-Q71](https://github.com/thepianistdirector/motion-foundry/issues/80) Build, check and install plugins: mf plugin check, a template, a guide and tamper detection · after Q70, Q04
- [MF-Q72](https://github.com/thepianistdirector/motion-foundry/issues/81) Ship two animated title styles as plugins: a lower third and a centred headline · after Q70
- [MF-Q73](https://github.com/thepianistdirector/motion-foundry/issues/82) Export the picture exactly with a safe FFmpeg runner that shows progress and cancels cleanly · after Q61, Q69

### W5 · Play the exported demo

2-15 February 2027 · Decode a two-shot MP4. Check the cut against the beat, title bounds, gain and fades. Compare a lossless excerpt to the full render and inspect the caption at phone size.

- [MF-Q38](https://github.com/thepianistdirector/motion-foundry/issues/44) Draw plugin titles into the rendered video · after Q72, Q69, Q75, Q53
- [MF-Q74](https://github.com/thepianistdirector/motion-foundry/issues/83) Hear the exact mix in every export: volume, mutes and fades from plan to file · after Q67, Q69, Q73, Q04
- [MF-Q75](https://github.com/thepianistdirector/motion-foundry/issues/84) Render a project to a checked, playable MP4 with mf render, with loudness matched for the web · after Q73, Q74, Q04
- [MF-Q76](https://github.com/thepianistdirector/motion-foundry/issues/85) Review changes fast: partial renders, size presets and exact snapshot frames · after Q64, Q75, Q04

### W6 · Rebuild the story from scratch

16 February - 1 March 2027 · Run the tutorial on a clean checkout. Check four stories in CI, align a flash and beep on variable-rate input, verify test package checksums and open the same edit read-only.

- [MF-Q10](https://github.com/thepianistdirector/motion-foundry/issues/12) Open a project in a first desktop window (read-only) · after Q04
- [MF-Q41](https://github.com/thepianistdirector/motion-foundry/issues/47) Catch broken renders automatically with mf lint · after Q75, Q04
- [MF-Q44](https://github.com/thepianistdirector/motion-foundry/issues/50) Write the first-video tutorial · after Q77, Q41, Q67
- [MF-Q59](https://github.com/thepianistdirector/motion-foundry/issues/66) Publish test builds of mf from CI with checksums · after Q77
- [MF-Q77](https://github.com/thepianistdirector/motion-foundry/issues/86) Prove in CI on every change that four sample videos render, repeatably · after Q63, Q66, Q75, Q38, Q76, Q41, Q04
- [MF-Q78](https://github.com/thepianistdirector/motion-foundry/issues/87) Use screen recordings as clips: variable frame rate footage lands on exact frames · after Q62, Q75, Q04

## Engineering milestones and quests

Use the [full briefs](tanduna/quests.json) for tests, exclusions, allowed paths, budgets and commands. Each linked issue is one PR. Check both surfaces for claims and wait for prerequisites to merge even when a publication shows a task as ready. The [contributor guide](CONTRIBUTING.md) explains the checks.

M1 covers the portable contract (MF-01, merged Q01–03). M2 adds editing and the first plugin host (MF-02 and MF-04). M3 adds the headless export (MF-05). M4 brings the desktop and synchronized preview (MF-03 and MF-06), followed by M5 motion and audio, M6 GPU preview and QA, M7 recording tracks and SDK, M8 multi-format delivery and M9 signed packages.

## The next 12 months

### Q1 · Dec 2026–Feb 2027 · From raw clips to a checked MP4

Build a one-minute product demo from the terminal. The first test is a four-second cut you can check by eye and ear.

- Inspect the story, remove two generated inputs and list both missing paths. Restore them, probe their lengths and undo a test split. Check a motion curve at its endpoints.
- Import two shots and a beat. Cut at frame 60, set a short caption and lower the bed. Reopen the file and inspect the same positions. Relink a moved shot.
- Dry-run a batch, undo a bad trim and compare saved bytes. Check the title window and cut in the graph. Reject a plugin that requests filesystem access.
- Check the two title packs in isolation. Compare the picture before, inside and after the crossfade, then cancel a second job without leaving a final file.
- Decode a two-shot MP4. Check the cut against the beat, title bounds, gain and fades. Compare a lossless excerpt to the full render and inspect the caption at phone size.
- Run the tutorial on a clean checkout. Check four stories in CI, align a flash and beep on variable-rate input, verify test package checksums and open the same edit read-only.

### Q2 · Mar–May 2027 · Finish the same edit by hand

Open the command-line project in a Tauri studio on Linux, macOS and Windows. Use the keyboard to trim a shot, play it in sync, undo and export.

- For v0.1, compare preview and decoded output around every cut, animated title, crossfade and volume change in the one-minute story.
- Recover an interrupted save. Restore a moved clip without shifting the next beat. Reopen and compare the edit and decoded boundaries.
- For v0.2, add spring motion, EQ, compression, meters and automatic voice ducking. Compare the gain envelope against a reference mix.

### Q3 · Jun–Aug 2027 · Make the next release video from a diff

Combine a code change, screen or terminal capture and narration. Rebuild after changing one step.

- Trace each highlight, SVG callout and cursor zoom back to a source event. A seeded freeze or sync slip must fail automated review.
- Test the 1080p60 GPU preview target on named machines and record dropped frames and pixel differences against software output.
- Develop and reload a pack locally. Repeat golden-frame tests and reject an undeclared capability.

### Q4 · Sep–Nov 2027 · Deliver three cuts from one project

Target v1.0 with wide, portrait and square exports, offline captions and verified packages.

- Keep nested edits, beats and SRT or VTT cues aligned at 16:9, 9:16 and 1:1. Inspect each at 360 pixels wide for clipping.
- Compare hardware output to a software reference with documented tolerances. Keep a deterministic fallback.
- Verify signatures, rebuild installers on all three platforms and check FFmpeg licensing. Reject a tampered community pack before install.

## Beyond the first year

By 2029, teams can maintain tutorials alongside the products they explain. Regenerate a localized walkthrough from a release change and review the affected frames and mix in the same pull request. Have another creator reproduce the edit offline with licensed community packs and a readable rights manifest.

By 2031, a creator can reopen an old demo outside the original editor. Round-trip a v1 archive through two independent tools and compare decoded timing and media references. Rebuild offline with an archived toolchain. Document each migration and exercise recovery with an independent maintainer.

Only merged work with passing checks and evidence for every criterion counts. A draft, a mockup or an unmeasured target cannot establish a release.
