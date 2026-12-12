# Motion Foundry

**Our ambition is to build the world's best open AI-native professional video editor.**

Keep the actor’s pause. Try three different cuts. Change the music without losing the performance. We want a first-time storyteller and a professional team to share one editable project, from manual 4K cutting through color, compositing, sound and delivery. AI suggestions should be optional, visible on the timeline and easy to reject.

The [approved first year](AGENTS.md#ratified-project-direction) starts with a local studio for engineering teams, creators and agents making demos from code. The desktop and headless CLI will share one inspectable JSON project and render graph. The professional editor is the longer-term aim.

**On main today** you can validate, save and reopen a sample edit with Rust. The desktop editor, AI assistant and production exporter are planned. See [what has landed](PROGRESS.md).

**Try the editing prototype.** [Audition two cuts and reject a stale suggestion](docs/first-cut.md#compare-two-cuts) or share timing for just one edit. The guide covers a checkout with both crates and the separate PRs while they are in review. The examples need no model, account or media download.

## Try the edit

With stable Rust and Git installed, run these commands in a fresh directory. Cargo downloads the locked dependencies on the first run. No footage or FFmpeg is required.

```bash
git clone https://github.com/thepianistdirector/motion-foundry.git
cd motion-foundry
cargo test --locked -p mf-project
```

Look for `atomic_save_and_reopen_round_trip_everything` and `missing_media_is_reported_per_asset_without_touching_the_edit` in the passing tests. Open the [sample project](fixtures/projects/one-minute-story.valid.json). Frame 900 marks the centre of the transition, two seconds into the second source. The surrounding crossfade lasts one second.

[Walk through the cut](docs/first-cut.md) · [Read the format](schemas/project.v1.schema.json) · [See the roadmap](ROADMAP.md)

## Make a first contribution

Take the [cut review exercise](docs/first-cut.md#compare-two-cuts). As an editor, describe the moment that must survive a faster cut. As a developer, try to reproduce a lost manual edit or a one-frame slip. As an accessibility reviewer, check caption placement at 360 pixels wide. Include the expected frame, actual frame and project revision in your report. Use only original or cleared material.

For new work, check the [quest list](tanduna/quests.json) and [Tanduna](https://tanduna.com/projects/motion-foundry) for prerequisites and claims. Follow the [contribution guide](CONTRIBUTING.md).

## Why keep the project local?

A recording can change while the timing stays fixed. Our goal is to let a script rebuild the demo and a person polish it in a desktop editor, both using one render plan. The [architecture decision](docs/adr/0001-architecture-and-plugin-sandbox.md) explains the clock, media tools and plugin boundaries.

![Concept drawing of the planned path from project file through a render graph to picture and sound.](docs/assets/tanduna/diagram-render-path.png)

*Design illustration of the planned renderer.*

Code and documentation use [AGPL-3.0-only](LICENSE). Document provenance and compatible licenses for all media, plugins, fonts and dependencies.
