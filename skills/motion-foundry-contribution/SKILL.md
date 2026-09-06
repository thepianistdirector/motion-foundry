---
name: motion-foundry-contribution
description: Implement or review one immutable Motion Foundry contributor task for the offline video, motion, and audio editor, with media correctness, capability isolation, and evidence-bound completion.
---

# Motion Foundry Contribution

Use this skill for one bounded Motion Foundry task that already has an immutable revision and is returning through human-reviewed contribution flow.

## Establish authority

Read the immutable task revision before changing anything. Treat its repository, base revision, model assignment, goal, body, acceptance criteria, dependencies, allowed and prohibited paths, commands, network policy, secret scope, and maximum permissions as the exact work envelope. This skill neither selects a global model nor waives approval. Stop if the checkout cannot be tied to the task base, a dependency is unaccepted, or required work exceeds that envelope.

Read the accepted architecture and license decision before implementation. Technology named in a plan remains provisional until that decision is accepted. Only the ratified bootstrap task may acquire the approved dependency and development media-backend graph from its restricted sources. Later tasks work offline from locked inputs; they must not download, replace, or silently fall back to another FFmpeg or ffprobe. Run the repository's media-backend verification command before media-dependent work.

Preserve existing changes. Keep the diff inside the task's allowed paths and do not commit generated media tools, caches, exports, credentials, or unrelated formatting.

## Preserve editor invariants

- Use the ratified integer timebase as the authority for source ranges, timeline positions, cuts, titles, transitions, audio envelopes, preview, save, and export. Do not derive project time from display pixels, floating-point playback callbacks, or encoded output.
- Compile project intent into the normalized render graph. Preview and export adapters consume that contract. Test samples immediately before, at, and after every affected cut, title, transition, fade, seek, or loop boundary. Record any ratified platform tolerance; never widen it to make a failure pass.
- Use only lawful corpus media. Preserve its provenance, license, generation recipe, expected probe data, and source bytes. Reproduction runs offline with the ratified backend into temporary locations and never rewrites committed fixtures implicitly.
- Keep WebView code unprivileged. Tauri UI requests narrowly typed operations; Rust owns allowlisted filesystem access, media-process invocation, cancellation, cache boundaries, and atomic writes. Pass paths as arguments without shell interpolation. Packs are inspectable data and assets, never arbitrary code, process, network, or filesystem authority.
- Cancellation must terminate owned work and leave no artifact marked complete. Save, collect, cache, and export write temporary siblings or task-local temporary data, validate results, and finalize atomically. Source media is never edited or deleted. Missing, changed, corrupt, unsupported, degraded, cancelled, and failed states remain distinct and recoverable.

## Implement and prove the task

Inspect current source and the nearest instructions, then implement the smallest coherent behavior satisfying the revision. Do not add a dependency, codec, platform claim, command, path, or product feature outside the accepted task; return architecture or license changes to the decision gate.

Before relying on a test command, run its discovery or list mode and record that it selects more than zero task-relevant tests. Add or update tests only for behavior that can fail. Cover the successful path plus representative invalid input, unavailable media or backend, cancellation, stale callback or retry, permission denial, and atomic-failure paths relevant to the change. Run every required command from the immutable revision with its declared network and permission limits. A zero-test run, skipped required corpus, weakened assertion, or unverified generated fixture is a failure.

For user-visible changes, exercise the real desktop workflow and inspect accessibility state, focus, console diagnostics, child-process cleanup, and resulting project or media artifact. For packaging or platform work, report only operating systems and architectures actually built and run with the exact candidate. A local build is not signing, notarization, publication, release, user validation, or support for an untested platform.

Close with the exact changed paths, discovered and executed test counts, command results, runtime and corpus evidence, backend and platform versions, failures, unknowns, and remaining approval gates. Return a reviewable contribution; publish, merge, tag, sign, upload, or announce it only when the immutable task and existing user authorization explicitly cover that action.
