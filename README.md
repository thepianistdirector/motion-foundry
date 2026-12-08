# Motion Foundry

Motion Foundry is building a free, open video studio for short videos such as product demos, release announcements and explainers. The goal: edit a video by hand in a desktop app, or describe it in a plain text file and let a script or an AI assistant build and render it, with both working on the very same project. Everything will run on your own computer: no account, no upload, no per-minute rendering bill.

![Code-like lines flow into a timeline of coloured clips and a sound wave, ending in a finished film frame.](docs/assets/tanduna/cover.png)

*Illustration of the goal, not a screenshot. The desktop studio does not exist yet.*

[Project on Tanduna](https://tanduna.com/projects/motion-foundry) · [Roadmap](ROADMAP.md) · [Progress](PROGRESS.md) · [Contributing](CONTRIBUTING.md)

## What changes for you

Making a one-minute video about your software today usually means hours in a paid editing app, dragging clips and animations by hand, and doing it all again when the product changes. Motion Foundry makes a video something you can rebuild. The whole edit lives in a small text file that you keep next to your code, compare between versions and change with a command. When the product changes, you change a line and render again, and the new video comes out exactly the same way every time.

The same file opens in a desktop editor, so a person can still fine-tune timing, animation and sound by eye. A script or an AI assistant can make the first cut and a person can finish it, without exporting and re-importing anything.

Effects and animated titles come as small add-ons that run locked away from your files, your network and your other programs, so installing one made by a stranger is safe.

![A small robot and an empty chair at a laptop share one glowing project file and the same timeline.](docs/assets/tanduna/scene-shared-project.png)

## Who it is for

- **Software teams** who want a demo or release video for every release without booking an editor.
- **People building AI assistants** that need to make videos and check their own work.
- **Creators and teachers** who want a free editor that keeps their projects in an open format they own.
- **Contributors** who enjoy Rust, TypeScript, graphics or audio and want a clearly scoped piece of a real product to build.

## What works today

The foundation is in place and tested on every change. The project file format is written down, with example projects, and a library reads, checks and safely saves projects: it keeps exact frame timing at all common frame rates, points out clips whose media file has gone missing, and never leaves a half-written file behind. The first command-line tools, the timeline editing engine, the animation curves and a sample-media generator are open for contributors right now.

**What does not exist yet:** You cannot edit, preview or export a video yet. There is no finished command-line tool, no rendering to video, no desktop app, no add-ons and no download. The plan below builds them in order, starting with the command-line tool and a first real MP4 within three months, and the desktop studio after that.

## Where it is going

- **Next 3 months:** a person or an AI assistant can build and render a one-minute video entirely from the command line, in six two-week waves of work (details in [ROADMAP.md](ROADMAP.md#the-next-3-months)).
- **12 months:** the desktop studio (Quarter 2), videos made automatically from code changes and recordings (Quarter 3), and version 1.0 with multi-format export, captions, signed downloads and a checked add-on catalogue (Quarter 4).
- **3 years:** the way open-source projects and software teams make and maintain their videos, and the video tool AI assistants use.
- **5 years:** video as easy to keep up to date as text, in an open project format other tools share.

![A project file becomes a graph of nodes and then a video frame with sound; a title is drawn inside a locked sandbox.](docs/assets/tanduna/diagram-render-path.png)

## How to run

Builds and full test suites run in GitHub Actions CI on `ubuntu-latest` for every PR. To run the same checks yourself:

```bash
# Rust: the portable project contract (mf-project)
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings

# Repository checks, quest validation and the project JSON Schema tests
python3 -m pip install -r requirements-dev.txt
python3 -B scripts/check_repo_hygiene.py
python3 -B scripts/validate_quests.py tanduna/quests.json
python3 -B -m unittest discover -s tests -p "test_*.py" -v
```

The project format is specified by [`schemas/project.v1.schema.json`](schemas/project.v1.schema.json); [`fixtures/projects/one-minute-story.valid.json`](fixtures/projects/one-minute-story.valid.json) is the canonical one-minute story. The `mf` command-line tool does not exist yet; its first commands are open quests in wave 1.

## How to contribute

You can contribute through **[Tanduna](https://tanduna.com/projects/motion-foundry)** or directly with a **GitHub pull request**:

1. Browse open contributor quests in [`tanduna/quests.json`](tanduna/quests.json) or [GitHub Issues labeled `quest`](https://github.com/thepianistdirector/motion-foundry/issues?q=is%3Aissue+is%3Aopen+label%3Aquest) (start with `good first issue` for self-contained starter quests) or claim a quest on [tanduna.com](https://tanduna.com/projects/motion-foundry).
2. Read [CONTRIBUTING.md](CONTRIBUTING.md), [AGENTS.md](AGENTS.md), and [skills/motion-foundry-contribution/SKILL.md](skills/motion-foundry-contribution/SKILL.md).
3. Claim the task by commenting on its GitHub issue, write a failing test first, keep the diff within the quest's scope paths, and open a PR with exact observed check results.

## License

All repository documentation and source code are licensed under `AGPL-3.0-only`. Third-party code, plugins, fonts, and sample media require explicit provenance and compatible license documentation before inclusion. See [LICENSE](LICENSE).
