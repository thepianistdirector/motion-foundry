# Agent work guide

This repository welcomes coding-agent assistance through Tanduna quests and GitHub pull requests. Always check [PROGRESS.md](PROGRESS.md) and the live repository files before assuming what already exists.

## Minimum task brief

Each GitHub issue or Tanduna quest (`tanduna/quests.json`) provides:

- **Title & Objective:** The observable behavior to deliver.
- **Dependencies:** Prior quests or crates that must be merged first.
- **Acceptance criteria:** Concrete checks and behavior required.
- **Scope paths:** Files or modules the task may modify.
- **Validation command:** Exact test or verification command(s) to run.
- **Expected deliverable:** Code, tests, fixtures, schema, or documentation returned via PR.

If a required field is missing or blocked by an unmerged prerequisite, surface the gap on the issue rather than guessing.

## Agent workflow

1. Read [AGENTS.md](AGENTS.md), [PROGRESS.md](PROGRESS.md), the linked issue/quest, and [skills/motion-foundry-contribution/SKILL.md](skills/motion-foundry-contribution/SKILL.md).
2. Confirm dependencies and current base branch state from source.
3. Write a failing test or verification check first, then make the smallest coherent change that turns it green.
4. Run the agreed validation commands and fix failures before opening a PR.
5. Open a PR with the proof template below, including `Built-by: <model-id>` when authored by an agent.

## Evidence language

Use exact states: **planned**, **implemented**, **checked locally**, **reviewed**, **merged**, and **released**. A generated patch is not a passing test; a local check is not green CI; a merged PR is not a binary release.

## Pull-request handoff template

```markdown
## What changed

## Why

Built-by: <model-id or human>
Task: <issue or quest link>

## Validation
- [ ] `<command>` — <observed output>

## Known limitations
```

Replace the `Built-by` placeholder with the actual author. Keep exactly one
author line. For `gpt-6.3-astra`, include one `Build-effort` line with the
actual effort (`high` or `xhigh`) anywhere in the description. Check the
target branch's allowlist before requesting review. Keep historical author
declarations unchanged.
