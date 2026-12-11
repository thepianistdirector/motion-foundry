# Blockers

Open items that require owner action or an external dependency. Newest first; remove entries once resolved.

## 2026-12-08 — Gemini 4 Neon review of PR #17 after its quota resets
Task/PR: [PR #17](https://github.com/thepianistdirector/motion-foundry/pull/17) (merged `e65e007`)   Branch: `main`
Blocked on: Gemini 4 Neon is out of quota today. PR #17 was authored by Claude Opus 5.5 and merged on the GPT-6.2 Astra approval alone under the owner's rule for this outage; `review-bound` reports failure on head `effee4f` with one of two required cross-family approvals (expected under the outage rule). The Neon review remains pending.
Options: Run the Neon review on `3fda44e..e65e007` after the reset and fix anything it finds in a follow-up PR.   Recommendation: Do that at the reset; no owner action needed unless Neon finds a material issue.
Evidence: PR #17 comments (verdict records for Astra and Opus, merge-gate note).

## Resolved · Tanduna repository connection

The [public project](https://tanduna.com/projects/motion-foundry) now links this repository. Published briefs include a repository connection, branch and base SHA. The 8 December connection blocker is historical. Individual contributor authentication is separate.
