# Contribute a change you can demonstrate

Start with the [working example](docs/first-cut.md) and the [six delivery windows](ROADMAP.md#the-next-3-months). For a first review, check the scalar curve tests from [Q11](https://github.com/thepianistdirector/motion-foundry/pull/91) at the tick before and after a spring settles. For documentation, [Q68](https://github.com/thepianistdirector/motion-foundry/issues/72) requires the validation CLI and resolution of the [published criteria](ROADMAP.md#points-to-resolve-before-implementation).

1. Look up the ID in [quests.json](tanduna/quests.json). Choose an open entry. Follow `superseded_by` for older IDs. For moved entries match the current Tanduna task ID in the [quarter plan](tanduna/quarter-plan.json).
2. Read the [Tanduna project](https://tanduna.com/projects/motion-foundry), issue and latest comments. Check all prerequisites against merged code. Respect existing claims. Claim the issue with a comment before coding. Pause on conflicts.
3. Start a branch from current main. Write a failing test first. The suggested `first_test` and `excludes` are review notes. The published scope, `scope_paths`, instructions and budget apply. Flag conflicts before starting. Follow every acceptance criterion and run `test_command` from the root. A future crate's command works only after the crate exists.
4. Open one draft PR per outcome. Include the ID, the failing case, exact results and remaining limits. Follow [AGENTS.md](AGENTS.md), the [agent guide](AGENT-WORK.md) and [contribution skill](skills/motion-foundry-contribution/SKILL.md). Keep the actual author model in the PR. Merging requires passing CI and two independent cross-family approvals bound to the current revision.

## Run the baseline checks

Use stable Rust with rustfmt and Clippy, Python 3.12 and a virtual environment outside the checkout. Activate the environment first.

```bash
python3 -m pip install -r requirements-dev.txt
python3 -B scripts/check_repo_hygiene.py
python3 -B scripts/validate_quests.py tanduna/quests.json
MF_REQUIRE_JSONSCHEMA=1 python3 -B -m unittest discover -s tests -p "test_*.py"
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```

## Quality expectations

- Satisfy acceptance criteria with the smallest coherent change.
- Preserve the rational integer timebase, normalized render graph parity, unprivileged WebView boundary, and capability-isolated WebAssembly/JS plugin sandbox.
- Preserve portable project data and explicit, recoverable failure states.
- Keep keyboard accessibility and reduced-motion support in scope for desktop UI work.
- Document license and provenance before adding any third-party dependency, plugin, font, or sample asset.

## Licensing contributions

By submitting a contribution, you agree that it may be distributed under `AGPL-3.0-only`, the repository license. Do not submit third-party code or media unless their origin and compatible license are explicitly documented.
