# Contributing to Motion Foundry

Motion Foundry welcomes code, design, documentation, testing, plugin, and lawful sample-media contributions. You can contribute through **[Tanduna](https://tanduna.com/projects/motion-foundry)** or directly with a **GitHub pull request**.

## Contribution flow

1. **Pick a bounded task:** Browse open issues labeled [`quest`](https://github.com/thepianistdirector/motion-foundry/issues?q=is%3Aissue+is%3Aopen+label%3Aquest) (look for `good first issue` if you are new) or pick a quest on [tanduna.com](https://tanduna.com/projects/motion-foundry). Check [ROADMAP.md](ROADMAP.md) and [PROGRESS.md](PROGRESS.md) for dependencies and current status.
2. **Confirm scope:** Comment on the issue if anything is unclear or if your approach touches architecture, dependencies, or schemas.
3. **Create a focused branch:** Keep one task per PR and keep unrelated changes out of the diff.
4. **Write tests first:** Add a failing test or check before implementing the fix or feature, and cover error, bounds, and cancellation paths where relevant.
5. **Run repository checks:** Run every check relevant to your change (starting with `python3 scripts/check_repo_hygiene.py`, plus crate/CLI tests once landed) and record the exact commands and observed output.
6. **Open a pull request:** Link the issue or quest ID, explain the problem and solution plainly, include validation output, and list known limitations.
7. **Review & merge:** Maintainers review PRs (with automated CI and cross-family AI review checks) before merging.

## Working with coding agents

Coding agents are welcome for design, implementation, testing, documentation, and review. Follow [AGENTS.md](AGENTS.md), [AGENT-WORK.md](AGENT-WORK.md), and [skills/motion-foundry-contribution/SKILL.md](skills/motion-foundry-contribution/SKILL.md).

In every PR, distinguish generated output from verified behavior, report only commands that actually ran, and never include credentials, private prompts, or local filesystem paths.

## Quality expectations

- Satisfy acceptance criteria with the smallest coherent change.
- Preserve the rational integer timebase, normalized render graph parity, unprivileged WebView boundary, and capability-isolated WebAssembly/JS plugin sandbox.
- Preserve portable project data and explicit, recoverable failure states.
- Keep keyboard accessibility and reduced-motion support in scope for desktop UI work.
- Document license and provenance before adding any third-party dependency, plugin, font, or sample asset.

## Licensing contributions

By submitting a contribution, you agree that it may be distributed under `AGPL-3.0-only`, the repository license. Do not submit third-party code or media unless their origin and compatible license are explicitly documented.
