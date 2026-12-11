# Progress

Baseline at `bcb7787` on 11 December 2026. Run the [quickstart](README.md#try-the-edit) to check the Rust project library.

## Implemented

- **T1 (PR #2, merged `31ba018`):** Contributor-ready docs (`README.md`, `ROADMAP.md`, `AGENTS.md`, `CONTRIBUTING.md`, `AGENT-WORK.md`, `skills/motion-foundry-contribution/SKILL.md`), owner-ratified direction, `LICENSE` leading-whitespace cleanup (`AGPL-3.0`), `PROGRESS.md`, `BLOCKERS.md`, hygiene checks, and `review-bound` CI workflows.
- **T2 (PR #13, merged `ba46a2f`):** 10 initial Tanduna contributor quests (`tanduna/quests.json`), quest schema/DAG validator tests, and matching GitHub issues #3–#12.
- **T2b (PR #16, merged `3fda44e`):** 12-month vision and Q1–Q4 roadmap across `README.md`, `ROADMAP.md` and `AGENTS.md`, laddering quests `MF-Q11` (#14) and `MF-Q12` (#15), and the `review-bound` publisher moved to default-branch `workflow_run` / `issue_comment` triggers.
- **T3a (PR #17, merged `e65e007`):** The M1 portable project contract: ADR-0001 (`MF-Q02` / #4), `schemas/project.v1.schema.json` with valid, schema-invalid and semantic-invalid conformance fixtures (`MF-Q01` / #3), and the `mf-project` crate (`MF-Q03` / #5): integer rational timebase, versioned project model, full validation (references, trims, overlaps, track kinds, centred crossfade handles, fades, 2^53 tick cap), per-asset missing-media diagnostics, canonical JSON and atomic save/reopen. Adds the Rust CI job (test, fmt, clippy) on `ubuntu-latest` and a `status` field in `tanduna/quests.json`.

- **T3b (PR #18, merged `84e0429`):** Post-merge sync: quest scope paths include `Cargo.toml` / `Cargo.lock`, Tanduna task ids in `tanduna/quests.json`, README / PROGRESS / BLOCKERS up to date.

- **Planning** · [#51](https://github.com/thepianistdirector/motion-foundry/pull/51) merged at `8b2992e` and [#68](https://github.com/thepianistdirector/motion-foundry/pull/68) at `bcb7787`. These changes describe targets.

## Published work queue

The [9 December plan record](https://github.com/thepianistdirector/motion-foundry/pull/69) reconciles three Tanduna publications. Of 80 published records, 53 were replaced. Forty-eight earlier briefs became 17, five moved with their identifiers and Q78 was added. The [publication history](tanduna/quarter-plan.json) preserves earlier attempts.

On 11 December, [Tanduna](https://tanduna.com/projects/motion-foundry) showed 0 of 27 active quests complete. Its eight groups span [six delivery windows](ROADMAP.md#the-next-3-months). Q01–03 landed earlier and sit outside that denominator.

## What can start?

Q04, Q05, Q11 and Q70 have no outstanding repository prerequisite at this baseline. Check claims first. Tanduna also lists Q10, Q61, Q68 and Q69 as available. Wait for Q04 before matching the inspection output, adding probe or documenting diagnostics. Wait for Q05 before Q69. Cross-publication dependencies can be absent from the public view.

## Submitted for review

The GitHub issues for [validation and inspection](https://github.com/thepianistdirector/motion-foundry/pull/90), [timeline edits](https://github.com/thepianistdirector/motion-foundry/pull/89) and [motion curves](https://github.com/thepianistdirector/motion-foundry/pull/91) have work claims and separate draft PRs. Each branch starts at the baseline above. None counts as a completed prerequisite in this snapshot.

## Still planned

The only workspace crate at this revision is `mf-project`. The CLI, timeline operations, graph, sandbox, sample generator, synced desktop preview and verified MP4 export remain open. The sample JSON is a timing reference. Its source media is not bundled.
