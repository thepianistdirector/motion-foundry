---
name: motion-foundry-contribution
description: Implement or review one bounded Motion Foundry contributor task for the local-first desktop and headless CLI video, motion, and audio studio, with media correctness, sandbox isolation, and evidence-bound completion.
---

# Motion Foundry Contribution

Use this skill for one bounded Motion Foundry quest or GitHub issue returning through PR review.

## Establish authority

Read the linked quest (`tanduna/quests.json`) or GitHub issue, [AGENTS.md](../../AGENTS.md), [ROADMAP.md](../../ROADMAP.md), and [PROGRESS.md](../../PROGRESS.md) before changing anything. Treat the task's scope paths, acceptance criteria, dependencies, and test command as the exact work envelope. Stop and note a blocker if a prerequisite is not yet merged or if required work exceeds that envelope.

Keep the diff inside the task's allowed scope and never commit generated media binaries, caches, rendered exports, credentials, local filesystem paths, or unrelated formatting.

## Preserve editor invariants

- **Integer rational timebase:** Use the ratified integer timebase as the authority for source ranges, timeline positions, cuts, titles, transitions, audio envelopes, preview, save, and export. Never derive project time from display pixels, floating-point playback callbacks, or encoded container guesses.
- **Normalized render graph:** Compile project intent into one normalized render graph consumed by both preview and headless export adapters. Test samples immediately before, at, and after every affected cut, title, transition, fade, seek, or loop boundary.
- **Dual surface parity:** Core capabilities must work headlessly via the `mf` CLI and inspectable JSON project files for engineering teams and AI agents, not only through GUI callbacks.
- **Lawful corpus media:** Use only lawful, documented media (prefer synthetic CC0 test fixtures generated deterministically via FFmpeg into temporary directories). Never commit undocumented third-party media.
- **Capability isolation (WebView & WASM/JS plugins):** Keep Tauri WebView UI unprivileged; Rust owns allowlisted filesystem access, `ffmpeg`/`ffprobe` process execution (strict argv, zero shell interpolation), cancellation, cache boundaries, and atomic writes. Sandboxed WebAssembly/JS plugins are supported from the start and must execute with strict resource limits and zero direct filesystem, network, or process authority.
- **Atomic writes & clean cancellation:** Cancellation must terminate owned child processes and leave no partial artifact labeled complete. Save and export write temporary siblings, validate results, and finalize atomically. Source media is never modified or deleted. Missing, moved, corrupt, unsupported, degraded, cancelled, and failed states remain distinct and recoverable.

## Implement and prove the task

Write a failing check or test first, then implement the smallest coherent change that satisfies the acceptance criteria. Do not add unapproved cloud services, paid AI APIs, or undocumented dependencies.

Cover the happy path plus invalid input, missing/moved media, bounds violations, cancellation, and atomic-failure paths relevant to the task. Record exact commands run, test counts, observed output, and any remaining limitations in the PR description.
