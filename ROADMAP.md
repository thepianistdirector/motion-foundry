> Historical initial outline. The expanded 10-wave, 40-task plan is being reviewed on [Tanduna](https://tanduna.com/projects/motion-foundry/roadmap). These original task identities are retained for history; they are not a claim of approved or completed work.

# Motion Foundry roadmap

This is a proposed plan for a project starting from zero. Every item below is unimplemented. The order expresses dependencies, not dates or delivery promises. No token or developer-time estimates are configured.

## Before implementation

- Confirm the first implementation approach and repository structure in a GitHub issue.
- Convert the selected task into a bounded issue with affected paths, validation commands, and review evidence.
- Preserve the dependency order unless a maintainer records a reason to change it.
- Keep task state honest: documentation alone does not complete an implementation task.

## Wave 1: Make the cut

**Outcome:** Imported media can be arranged and edited on a responsive, keyboard-usable timeline.

### MF-01 — Define the portable media project

**Status:** Planned; implementation has not started.  
**Dependencies:** No preceding task in this draft plan; repository setup and maintainer scoping still come first.  
**Goal:** Create the project model for imported assets, tracks, clips, timing, titles, transitions, audio settings, and export intent without embedding source media into every edit operation.

**Acceptance criteria**

- [ ] A saved project reopens with the same asset references, track order, clip timing, and settings.
- [ ] Missing or moved media is reported per asset and does not corrupt the remaining edit.
- [ ] Project times use one documented unit and preserve frame boundaries for the first export profile.
- [ ] The format includes a version and can be inspected without launching the editor.

Before work starts, a maintainer must turn this plan into a scoped GitHub issue with the chosen implementation approach, affected paths, and validation commands. Estimates are not configured.

### MF-02 — Build the first editing timeline

**Status:** Planned; implementation has not started.  
**Dependencies:** MF-01  
**Goal:** Implement import, trim, split, reorder, delete, snapping, playhead movement, and undo/redo for the milestone track limits.

**Acceptance criteria**

- [ ] A creator can assemble the milestone sequence with pointer or keyboard.
- [ ] Trim and split never reference media outside the source asset bounds.
- [ ] Undo and redo restore the exact prior edit state across every supported timeline operation.
- [ ] Zoom and horizontal navigation keep short and long clips editable on narrow and desktop layouts.

Before work starts, a maintainer must turn this plan into a scoped GitHub issue with the chosen implementation approach, affected paths, and validation commands. Estimates are not configured.

## Wave 2: Make it move and sound right

**Outcome:** The edit previews with synchronized playback, an animated title, a transition, and understandable audio controls.

### MF-03 — Create synchronized preview playback

**Status:** Planned; implementation has not started.  
**Dependencies:** MF-01, MF-02  
**Goal:** Render the base clip timeline into a local preview with synchronized picture and source audio while keeping dropped or unavailable frames visible.

**Acceptance criteria**

- [ ] Play, pause, seek, and loop use the same project timing model as export.
- [ ] The playhead, picture cuts, and source audio stay aligned across every base clip boundary.
- [ ] Preview slowdown or a missing frame is visible and never presented as a successful real-time preview.
- [ ] Reduced-motion mode keeps editing usable while limiting nonessential interface animation.

Before work starts, a maintainer must turn this plan into a scoped GitHub issue with the chosen implementation approach, affected paths, and validation commands. Estimates are not configured.

### MF-04 — Add the first title, transition, and audio tools

**Status:** Planned; implementation has not started.  
**Dependencies:** MF-03  
**Goal:** Ship one inspectable animated-title pack, one transition, and bounded clip/master audio controls through a documented pack contract.

**Acceptance criteria**

- [ ] The title exposes text, duration, placement, and a small set of documented style controls.
- [ ] The transition cannot extend beyond adjacent clip handles and explains when media is insufficient.
- [ ] Clip volume, master volume, mute, and fades produce visible values and audible preview changes.
- [ ] Titles, transitions, and audio-control changes stay synchronized in preview and use the project timing model consumed by export.
- [ ] A second sample pack can be added without editing the timeline core.

Before work starts, a maintainer must turn this plan into a scoped GitHub issue with the chosen implementation approach, affected paths, and validation commands. Estimates are not configured.

## Wave 3: Finish and share

**Outcome:** The complete sample project exports reliably and teaches contributors how to add compatible packs.

### MF-05 — Export the one-minute story

**Status:** Planned; implementation has not started.  
**Dependencies:** MF-03, MF-04  
**Goal:** Render the milestone project through one documented MP4 profile with progress, cancellation, failure details, and a playable output check.

**Acceptance criteria**

- [ ] Export uses the same timing, title, transition, and audio settings shown by the preview model.
- [ ] Progress distinguishes queued, rendering, muxing, completed, cancelled, and failed states.
- [ ] Cancellation leaves no output labeled complete and a retry starts from a clear state.
- [ ] The sample output opens in an ordinary player with the expected duration, picture, and audio streams.

Before work starts, a maintainer must turn this plan into a scoped GitHub issue with the chosen implementation approach, affected paths, and validation commands. Estimates are not configured.

### MF-06 — Publish the contributor-ready sample workflow

**Status:** Planned; implementation has not started.  
**Dependencies:** MF-01, MF-02, MF-03, MF-04, MF-05  
**Goal:** Provide a lawful sample project, an end-to-end editing tutorial, pack-author documentation, and a gallery that identifies bundled versus community content.

**Acceptance criteria**

- [ ] A new contributor can reproduce the milestone from the documented sample assets and steps.
- [ ] Every sample asset records its origin and permitted use.
- [ ] Pack documentation defines compatibility, editable parameters, preview behavior, and graceful failure.
- [ ] The gallery never implies review, endorsement, popularity, or compatibility that has not been checked.

Before work starts, a maintainer must turn this plan into a scoped GitHub issue with the chosen implementation approach, affected paths, and validation commands. Estimates are not configured.


## Completion evidence

A task can be marked complete only after its acceptance criteria are demonstrated in the repository, the relevant checks pass, and a human maintainer accepts the pull request. A generated patch, agent report, or local claim is not completion evidence by itself.
