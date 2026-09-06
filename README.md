# Motion Foundry

> Edit short videos, animate the story, mix sound, and export from an open studio.

**Status:** Planning repository. No application has been implemented yet. There are no releases, usage claims, funding claims, or completed roadmap items.

Motion Foundry is an open creative studio for people who want to cut short videos, shape motion graphics, and mix sound without surrendering their projects to a closed service. It begins with a dependable timeline and export path, then grows through a focused ecosystem of community-made title, transition, effect, and project-template packs that remain inspectable, remixable, and portable.

[Project on Tanduna](https://tanduna.com/projects/motion-foundry) · [Current roadmap and publication status](https://tanduna.com/projects/motion-foundry/roadmap)

![AI-generated concept reference for Motion Foundry](https://tanduna.com/project-references/motion-foundry-concept.png)

*AI-generated reference for what we want to build. This is not a screenshot of working software.*

## Why build this

We want a creator to own the project and its source media, and to understand what an edit will export. The first useful result is a dependable path from a few clips to a finished minute of video. A large effects catalog matters less than timing, audio sync, recovery and export that agree with the preview.

## First useful result

Import two video clips and audio, arrange and trim them, preview picture and sound in sync, add one animated title and one crossfade, adjust audio and export a playable MP4 using an explicitly approved codec profile. Reopening and recovering the project are part of that same workflow.

## Proposed technical starting point

Provisional desktop-first stack: a Tauri 2 shell; a React and TypeScript editor UI built with Vite; Rust crates for filesystem authority, media probing, export orchestration, cancellation, and atomic writes; an FFmpeg/ffprobe command-line adapter behind a narrow local interface; JSON Schema plus cross-language conformance fixtures as the portable project contract; WebView video/canvas and Web Audio adapters for interactive preview; and a normalized render graph shared conceptually by preview and export adapters. This gives contributors a familiar UI stack, keeps privileged file and process access in Rust, avoids uploading private media, and lets the project test preview/export parity. The main tradeoff is that WebView decoding differs by operating system while FFmpeg distribution, codec configuration, patents, and LGPL/GPL obligations vary by build. MF-001 must choose whether Motion Foundry discovers a user-installed FFmpeg or ships verified sidecars per platform, freeze versions and licenses, define supported operating systems and codecs, and reject any dependency or sample asset whose source and redistribution terms are unclear.

Wave 1 must ratify the architecture, exact versions, supported platforms, licenses and verification commands. No product dependencies are installed in this repository yet.

## Expanded development plan

The new plan contains **10 waves and 40 tasks**. It is undergoing Tanduna's written-plan review and maintainer approval, including explicit repository/base bindings, model choices, tests and downloadable skills. It is not an implementation or release claim.

| Wave | Outcome area | Tasks |
| --- | --- | --- |
| 1 | Ratify and bootstrap | 4 |
| 2 | Ingest and preserve media | 4 |
| 3 | Make the cut | 4 |
| 4 | Preview in sync | 4 |
| 5 | Shape motion and sound | 4 |
| 6 | Finish a playable story | 4 |
| 7 | Protect the edit | 4 |
| 8 | Make the studio usable | 4 |
| 9 | Measure and harden | 4 |
| 10 | Open the foundry | 4 |

Start with the foundation. Later work requires its prerequisites to be merged and accepted, and an execution revision pinned to the actual integrated base. A planning snapshot of today's documentation-only commit cannot prove that a future feature is ready to implement.

[ROADMAP.md](ROADMAP.md) preserves the original six-task outline as historical context. Use the expanded Tanduna plan and its current approval status for new work. Earlier rejected or replaced task versions remain history.

## Contribute through a reviewable task

1. Read the current Tanduna task and [CONTRIBUTING.md](CONTRIBUTING.md). Discuss open decisions before implementation. A GitHub issue can link the approved task and record any needed scope clarification.
2. Check its repository, exact base commit or resolved branch, dependencies, preferred model and explicitly allowed fallback, writable paths, required skill version, acceptance criteria and testing steps. Missing or provisional execution fields must be resolved before starting dependent work.
3. Use only a permitted model and effort. Record the actual tool/model evidence available; distinguish a requested model or self-declaration from a runtime-observed model. A result from an unapproved model is not an accepted contribution.
4. Make one bounded change, run the agreed checks and report passed, failed and untested behavior. A zero-test filtered command does not satisfy a testing requirement.
5. Return the work through a GitHub pull request with the task link and evidence. Lucas reviews and merges contributor PRs; choosing a task does not start an agent, merge code or publish a release automatically.

Code, design, documentation, testing and lawful assets can all be useful contributions. Do not invent users, test results, completed features or performance evidence.

## Public contribution skill

Read or download [motion-foundry-contribution](skills/motion-foundry-contribution/SKILL.md). The complete skill is a single public `SKILL.md` file and does not require private prompts or credentials. Use the commit-pinned download URL recorded in your task; the branch link below shows the latest document and is not an immutable execution binding.

[Download the current skill](https://raw.githubusercontent.com/thepianistdirector/motion-foundry/main/skills/motion-foundry-contribution/SKILL.md)

The skill explains project-specific invariants and evidence requirements. The task revision remains authoritative for the actual model, base, scope, permissions and checks. See [AGENT-WORK.md](AGENT-WORK.md) and [AGENTS.md](AGENTS.md) for the contribution boundaries.

## License

Repository documentation and future source code are licensed under AGPL-3.0-only. Sample media, fonts, effects, and community packs must record their origin and compatible license explicitly before inclusion.

See [LICENSE](LICENSE) for the full GNU Affero General Public License version 3 text. SPDX identifier: `AGPL-3.0-only`.
