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

## Review preflight

Run this check in a clean checkout of the current default branch, under the
repository owner's existing authenticated environment. It reads the standard
`GITHUB_REPOSITORY`, `PR_NUMBER` and `GITHUB_TOKEN` environment variables.
Never supply credentials in a command or run candidate code with write access.
For an eligible Astra author, the independent pair would be

```sh
python3 -I -B .github/scripts/check_review_bound.py --preflight claude-opus-5-5:high gemini-4-neon:high
```

Use the real reviewer IDs and effort. A zero exit means the current head has a
status linked to a successful run of the installed consumer, the model pair
is eligible, and the owner can read the unlocked PR's receipt channel.
The status itself can still be red while approvals are missing. The check
makes no writes and cannot prove that a future write will succeed. Stop on
failure, missing access, an unsupported author or an unverified delivery path.
Do not request another review to test the setup.

## Review receipts

The default branch handles CI completion and PR comment changes. The trusted
checkout supplies both the checker and its model map, including for stacked
and fork PRs. The PR description is a consistency check only. Keep historical
model IDs unchanged. A newer policy cannot relabel earlier work.

Only the repository owner's PR issue comments beginning with
`<!-- review-bound v1 -->` and containing one fenced JSON object are read.
Each current receipt binds `author_model`, `head_sha`, `base_sha` (the actual
merge base) and integer `round` from 1 through 3. Include `author_effort` when
the PR declares build effort. A vote also needs `reviewer_model`, `effort`
and `verdict`. Only two explicit current `APPROVE` votes from different
families independent of the author can pass. Use high effort for Opus and
Neon, and high or xhigh for Astra 6.3. A later change request revokes its
family's approval.

For a correction after the third round, the owner can record a single
`BUILDER_FIXED` receipt with the same binding, `round` 3, `pr_number`, and
`evidence_id` (16 or 64 lowercase hex digits). Include all of the following.

- `rounds` lists rounds 1, 2 and 3 in order with each reviewed `head_sha`,
  the same verified `base_sha`, `round`, and `findings` IDs. Each `reviews`
  pair preserves the technical verdict (`APPROVE`, `CHANGES` or
  `NEEDS_EVIDENCE`) and supplementary outcome (`FINDINGS` or `CLEAR`), each
  with the actual reviewer model and effort. The reviewed commits must form
  an ancestry chain ending before the corrected head.
- `corrections` covers every finding once with `finding`, `correction`,
  `command`, `before` beginning with `FAIL ` and `after` beginning with
  `PASS `, including observed results. Keep unresolved or disputed items open.
- `final_reviews` contains two independently obtained approval records bound
  to the corrected head, merge base, author and round 3. Earlier decisions,
  supplementary findings and the builder's correction never supply approvals.

The checker verifies structure, identity, ancestry and scope. The owner must
verify the underlying reports and test results. Never fabricate missing
rounds or votes, post private material, or treat a preflight as approval.
