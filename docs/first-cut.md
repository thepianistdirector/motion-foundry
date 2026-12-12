# Where exactly does the shot change?

## Try it today

Start at the repository root after the [quickstart](../README.md#try-the-edit). With Python 3, read the actual [one-minute edit](../fixtures/projects/one-minute-story.valid.json) without changing it.

```bash
python3 - <<'PY'
import json
from pathlib import Path
p = json.loads(Path("fixtures/projects/one-minute-story.valid.json").read_text())
rate = p["frame_rate"]
step, remainder = divmod(p["timebase"]["ticks_per_second"] * rate["den"], rate["num"])
assert remainder == 0
cut = p["tracks"][0]["clips"][1]["timeline_start_ticks"]
half = p["transitions"][0]["duration_ticks"] // 2
print("Cut", cut // step, "blend frames", (cut-half) // step, "through", (cut+half) // step - 1)
PY
cargo test --locked -p mf-project missing_media
cargo test --locked -p mf-project atomic_save_and_reopen
```

Expect `Cut 900 blend frames 885 through 914`. At 30 fps each frame spans 2,000 of the project's 60,000 ticks per second. Frame 884 precedes the blend. Frame 915 follows it. The second clip starts at source tick 120,000, so its first two seconds provide spare footage for the transition. The title occupies frames 60 through 179. The music fades in over one second and out over two.

The JSON describes three files under `media/`. Their bytes are absent from this checkout. A valid edit can still reference missing footage. Keep the project intact, restore the original files beside it at the declared paths, check their identity and run the media check again. The tests above exercise a temporary directory. They do not inspect your own footage. A relink command is planned in [MF-Q62](https://github.com/thepianistdirector/motion-foundry/issues/73).

## A smaller export target

For the first playback check, use two original generated shots and a 48 kHz beat. Keep this four-second test separate from the one-minute crossfade fixture. Count frames and samples from zero.

| Action | Expected result at 30 fps |
| --- | --- |
| Place two two-second shots back to back | Frame 59 shows shot A. Frames 60 and 61 show B. The beat starts at sample 96,000. |
| Caption the second shot with “Ready to share” | High-contrast text appears on frames 60–119, stays within the safe area and reads at 360 pixels wide. |
| Lower the backing tone to half gain | Compare decoded levels away from the beat and fades. Keep both channels in sync. |
| Trim the last shot too early, then undo | Canonical project bytes match the saved edit. Close and reopen before exporting again. |
| Move an input and retry | Identify the missing path. Keep the edit and any previous output intact. Restore the file and retry. |

Decode the MP4 and count 120 frames. Compare the picture and sound immediately before, at and after the cut. Record the measured beat offset and codec tolerance. Use lossless samples for exact comparisons. A matching container duration alone cannot prove sync.

This is an acceptance example for the [roadmap](../ROADMAP.md). The library alone cannot create that movie.

## Compare two cuts

The example uses `mf-timeline` and `mf-cli`. If your checkout already contains both crates, start at [Keep the human edit](#keep-the-human-edit) in its root. You can run every example below in that one directory. The sample describes an edit without bundled footage. These commands inspect timing and produce editable JSON.

### Set up separate drafts if needed

The original baseline lacks both commands. To try the [timeline](https://github.com/thepianistdirector/motion-foundry/pull/89) and [inspection](https://github.com/thepianistdirector/motion-foundry/pull/90) drafts before integration, run this block once from a clean clone. Pick unused worktree directories and record both revisions.

```bash
git fetch origin refs/pull/89/head
git rev-parse FETCH_HEAD
git worktree add --detach ../mf-audition FETCH_HEAD
git fetch origin refs/pull/90/head
git rev-parse FETCH_HEAD
git worktree add --detach ../mf-inspection FETCH_HEAD
```

### Keep the human edit

Use the repository root or, for separate drafts, the root of `mf-audition`. Keep this shell open for the next step.

```bash
sample=fixtures/projects/one-minute-story.valid.json
scratch=$(mktemp -d)
printf 'offer 899\noffer 901\nroll 902\nkeep 1\nshow\n' | cargo run --quiet --locked -p mf-timeline --example audition -- "$sample" clip-1 clip-2 > "$scratch/manual.json"
printf 'offer 899\nkeep 1\nundo\nshow\n' | cargo run --quiet --locked -p mf-timeline --example audition -- "$sample" clip-1 clip-2 > "$scratch/undo.json"
cmp "$sample" "$scratch/undo.json"
```

A roll extends one shot and shortens its neighbour by the same amount. In the first run a manual cut at frame 902 supersedes both offers. Expect a stale offer warning. The second run accepts a fresh offer and undoes it. The comparison should exit successfully without printing differences.

You can also run the example interactively. Keep at most 32 pending offers. After a change, ask for a fresh offer. Old numbers are never reused. Undo history keeps full projects in memory until the session ends. These typed offers simulate an assistant. No model runs.

### Share only the selected timing

In a combined checkout, stay in the same directory. For separate drafts, run `cd ../mf-inspection` in the same shell. Compare the original cut with your saved correction.

```bash
cargo run --quiet --locked -p mf-cli -- inspect --cut clip-1 clip-2 "$sample"
cargo run --quiet --locked -p mf-cli -- inspect --json --cut clip-1 clip-2 "$scratch/manual.json"
```

Expect the original at frame 900 and a `mf.cut.v1` report with `cut_ticks` of 1,804,000 (frame 902). Check that the music track and duration in `manual.json` match the original project. The report includes the selected source ranges and transition length. It omits paths, names, caption text and music. Review timing before sharing. A read-only report cannot authorize an edit or identify which revision is current.

## Check the decoded picture and mix

For the four-second target above, export 16:9, 9:16 and 1:1 from the same approved timeline. Layout may change. Timing must survive. Use a distinct source-frame marker, an independently known beat and a caption reference.

- Decode each delivery and check all 120 presentation timestamps, frame identities and caption windows. Expect A on 0–59 and B on 60–119. Compare the lettering with the reference at 360 pixels wide and inspect for collisions. Report the first mismatching frame.
- Correlate a known cue in each 48 kHz channel around sample 96,000. For this fixture allow 48 samples of AAC offset and 0.035 absolute error around the 0.5 amplitude ratio. Report priming or tail padding separately. Compare PCM exactly on lossless runs.
- Reopen and repeat. Reject a one-frame caption slip, duplicated source frame, delayed cue or omitted gain change even if duration matches. Verify that missing inputs preserve both the prior movie and the edit.

These checks specify a future integrated exporter. Passing a library test or a fixture-specific encode cannot establish preview parity.
