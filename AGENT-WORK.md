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

Before spending a review round, start in a clean checkout of the deployed
default branch. Use the owner's existing authenticated environment with
`GITHUB_REPOSITORY`, `PR_NUMBER` and `GITHUB_TOKEN`. Never paste credentials
into commands or execute candidate code with write access. Supply the true
author and two independent reviewers, for example

```sh
python3 -I -B .github/scripts/check_review_bound.py --preflight gpt-6.3-astra@high claude-opus-5-5@high gemini-4-neon@high
```

Use `external` only for a non-owner contributor without model or effort lines.
Use `@high` for Opus and Neon. Astra 6.3 also accepts `@xhigh`. A new model
author declares the same effort in one `Build-effort` line. The reader also
recognizes the Build Commons spelling `Built-by-effort`. Never use both.

The read-only check requires three different families, owner access to the
unlocked comment channel, matching deployed files, a live target and a status
from a completed run of the installed reader on the default revision. A
successful reader job may report missing approvals as a red commit status.
Stop on any preflight failure. Repeat after changes to the PR, target or
reader. A preflight grants no approval.

## Review receipts

Motion Foundry adapts the [Build Commons evidence contract](https://github.com/thepianistdirector/build-commons/blob/83ac4e327a241276479d77bacda5b25272d54f85/.github/review-bound.md)
locally in Python. The default branch handles `issue_comment` creation,
edits and deletions on open PRs, plus completion of the read-only CI workflow.
CI already listens for PR edits. Only the trusted evaluation job writes the
`review-bound` status. Candidate code, artifacts and description summaries
cannot supply approvals. Ordinary CI and integration requirements still apply.

Only original, unedited owner comments starting with
`<!-- review-bound v1 -->` and containing one fenced JSON object count.
Use a new record for a correction or objection. Keep prior records intact.
Never publish private reports or session links.

- Bind `head_sha`, `base_sha` (merge base with the live target), integer
  `round` from 1 to 3, `author_model`, and `author_effort` if declared.
  Include `pr_body_sha256`, the lowercase SHA-256 of the trimmed UTF-8 body.
  Use full commit IDs and full 64-character digests. Preserve literal historical
  identities. Neither `gpt-6` nor `gpt-6.2-astra` identifies Astra 6.3.
- Each vote carries `reviewer_model`, `effort` and `verdict`. Two independent
  families outside the author's family must approve the current revision.
  Later objections revoke votes. A supplemental `CLEAR` never supplies a vote.
- For a third-round correction, record `verdict` as `BUILDER_FIXED` with
  `evidence_sha256` and no reviewer model. In `rounds`, list each numbered
  `round`, its `head_sha`, the same verified `base_sha`, and the numeric
  `technical` and `supplementary` IDs of the two earlier owner comments.
  The original comments bind the reviewed body, actual verdicts and
  `findings` arrays. Preserve every finding ID. Unverified results cannot
  qualify. For each ID include one entry in `fixes` with `id`, `finding`,
  `correction`, `test`, `before` starting with `FAIL ` and `after` starting
  with `PASS `. Include distinct observations. Ordinary corrections still
  require two separate current round-three approvals after the correction
  receipt. Never substitute inline verdicts or launch a fourth audit.

### Withdrawal history

Keep withdrawals visible. Each evaluation with owner records adds an
`rb1` suffix to its existing status, identifying the PR, last observed
comment ID and a fingerprint of the ordered IDs. The reader also checks
the original marker on edit and deletion events. If a previously observed
record disappears, older votes cannot restore a pass. Only fresh independent
approvals after the affected history can satisfy this additional check.
A status never supplies a vote. Unreadable history blocks a pass. A deletion
that predates both an observed record and a delivered event cannot be
reconstructed from the remaining comments.

A correction for a different full head SHA stays in history. Malformed
corrections still block. Each linked record and round must agree with any
repository, PR and live target identifiers it carries.

### Pinned historical evidence

The default revision's `groupedReviews` registry limits recovery to its exact
repository, PR, candidate, reviewed parent, merge base, outcomes and digests.
Only an owner-authored, same-repository PR with verified Astra 6.3 attribution
can qualify. The policy draft is excluded. An absent archive grants nothing.
A digest cannot establish authorship or verify a report's contents.

For the historical batch, bind each original pair to the pinned Opus and
Astra `review_id` digests. The final owner record adds `repo`, `pull_number`,
`target_sha` (live branch tip), `mode` set to `neon-quota-outage`,
`quota_evidence_sha256` and `evidence_sha256`. No intervening owner record
or later withdrawal can be omitted.

- An unchanged candidate needs Opus `APPROVE` and Astra `CLEAR`, both with
  empty findings and the evidence digest. The last record uses
  `kind` `grouped_review`, `verdict` `RECORDED` and both comment IDs.
- A correction uses `kind` `builder_correction` and the three-round
  `BUILDER_FIXED` format above. The final Opus result must approve the sole
  parent without findings. Include `reviewed_parent`, `checks` and
  `check_run_id` (the Actions workflow run ID). The reader checks parentage and
  a successful Motion Foundry pull-request CI run for that exact corrected SHA.

The owner verifies private provenance and observed test results. The reader
does not execute evidence commands. Missing or disputed evidence stays open.
