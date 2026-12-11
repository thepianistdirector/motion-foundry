# Motion Foundry

**Make a product demo you can update with the next release.** Keep the cuts, captions and sound settings in a readable JSON file beside your code. A creator can review the edit and a teammate can check exactly what changed.

Today you can check and reopen a sample edit with the Rust library. The command-line editor, desktop preview and MP4 exporter are planned. The [project status](PROGRESS.md) tracks what has landed.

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

Try to break [the draft media check](https://github.com/thepianistdirector/motion-foundry/pull/90). In a temporary copy of the example, make one source path a directory and leave the other two missing. Check for three separate diagnostics and verify that the project stays unchanged. Compare your result with the [validation brief](https://github.com/thepianistdirector/motion-foundry/issues/6) before proposing a regression test.

For new work, check the [quest list](tanduna/quests.json) and [Tanduna](https://tanduna.com/projects/motion-foundry) for prerequisites and claims. Follow the [contribution guide](CONTRIBUTING.md).

## Why keep the project local?

A recording can change while the timing stays fixed. Our goal is to let a script rebuild the demo and a person polish it in a desktop editor, both using one render plan. The [architecture decision](docs/adr/0001-architecture-and-plugin-sandbox.md) explains the clock, media tools and plugin boundaries.

![Concept drawing of the planned path from project file through a render graph to picture and sound.](docs/assets/tanduna/diagram-render-path.png)

*Design illustration of the planned renderer.*

Code and documentation use [AGPL-3.0-only](LICENSE). Document provenance and compatible licenses for all media, plugins, fonts and dependencies.
