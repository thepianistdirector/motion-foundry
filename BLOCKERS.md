# Blockers

Open items that require owner action or an external dependency. Newest first; remove entries once resolved.

## 2026-12-08 — Gemini 4 Neon review of PR #17 after its quota resets
Task/PR: [PR #17](https://github.com/thepianistdirector/motion-foundry/pull/17) (merged `e65e007`)   Branch: `main`
Blocked on: Gemini 4 Neon is out of quota today. PR #17 was authored by Claude Opus 5.5 and merged on the GPT-6.2 Astra approval alone under the owner's rule for this outage; `review-bound` reports failure on head `effee4f` with one of two required cross-family approvals (expected under the outage rule). The Neon review remains pending.
Options: Run the Neon review on `3fda44e..e65e007` after the reset and fix anything it finds in a follow-up PR.   Recommendation: Do that at the reset; no owner action needed unless Neon finds a material issue.
Evidence: PR #17 comments (verdict records for Astra and Opus, merge-gate note).

## 2026-12-08 — Connect the GitHub repository to the Tanduna project
Task/PR: Tanduna tasks for MF-Q04..MF-Q12   Branch: `main`
Blocked on: The Tanduna project `motion-foundry` has no repository connection, so its tasks carry `repositoryId: null` and no structured requirements block (that block needs a repository connection id). Connecting a repository is a project setting only the owner can change.
Options: Connect `thepianistdirector/motion-foundry` in the Tanduna project settings, then the director sets per-task requirements; or leave tasks as they are (goal, body, acceptance criteria, paths and commands are already set).   Recommendation: Connect the repository.
Evidence: `tanduna.projects.get` shows no repository; tasks created with `repositoryId: null`.
