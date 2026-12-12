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

These experiments run on two separate draft branches. The baseline on main does not include either command. Record the fetched revision with each result. Use a fresh directory for each worktree. The sample has no bundled footage. You can inspect its edit decisions and keep editable JSON without rendering anything.

### Keep the human edit

From the root of a clean clone, check out the [timeline example](https://github.com/thepianistdirector/motion-foundry/pull/89) at its current draft head.

```bash
git fetch origin refs/pull/89/head
git rev-parse FETCH_HEAD
git worktree add --detach ../mf-audition FETCH_HEAD
cd ../mf-audition
printf 'offer 899\noffer 901\nroll 902\nkeep 1\nshow\n' | cargo run --quiet --locked -p mf-timeline --example audition -- fixtures/projects/one-minute-story.valid.json clip-1 clip-2
```

A roll extends one shot and shortens its neighbour by the same amount. Here the editor tries two suggestions, then makes a manual cut at frame 902. Accepting the first offer must fail as stale. The edited project on stdout should place the second clip at tick 1,804,000. The music and total duration stay fixed. The original file is unchanged.

Try the example interactively without the pipe. Enter `offer 899`, `keep 1`, `undo`, then `show` on separate lines. Expect the original JSON. Keep at most 32 pending offers. After a change, ask for a fresh offer. Old numbers are never reused. Undo history keeps full projects in memory until the session ends. These typed offers simulate an assistant. No model runs.

### Share only the selected timing

From the original clone, use the [inspection draft](https://github.com/thepianistdirector/motion-foundry/pull/90).

```bash
git fetch origin refs/pull/90/head
git rev-parse FETCH_HEAD
git worktree add --detach ../mf-inspection FETCH_HEAD
cd ../mf-inspection
cargo run --quiet --locked -p mf-cli -- inspect --cut clip-1 clip-2 fixtures/projects/one-minute-story.valid.json
cargo run --quiet --locked -p mf-cli -- inspect --json --cut clip-1 clip-2 fixtures/projects/one-minute-story.valid.json
```

Expect a Markdown table and a `mf.cut.v1` JSON report at frame 900. The selected source ranges and transition length are visible. Paths, names, caption text and music are omitted. Review timing before sharing. A read-only report cannot authorize an edit or identify which revision is current.

### Check the manual correction in the other draft

From the inspection worktree, run the audition example against the same source and inspect its output. Keep the temporary JSON separate from the original.

```bash
sample=fixtures/projects/one-minute-story.valid.json
scratch=$(mktemp -d)
printf 'offer 899\nroll 902\nkeep 1\nshow\n' | cargo run --quiet --locked --manifest-path ../mf-audition/Cargo.toml -p mf-timeline --example audition -- "$sample" clip-1 clip-2 > "$scratch/manual.json"
cargo run --quiet --locked -p mf-cli -- inspect --json --cut clip-1 clip-2 "$scratch/manual.json"
printf 'offer 899\nkeep 1\nundo\nshow\n' | cargo run --quiet --locked --manifest-path ../mf-audition/Cargo.toml -p mf-timeline --example audition -- "$sample" clip-1 clip-2 > "$scratch/undo.json"
cmp "$sample" "$scratch/undo.json"
```

Expect a stale offer warning, then `cut_ticks` of 1,804,000 (frame 902). Compare the music track with the original. It should be unchanged. The final comparison should exit successfully without printing differences.

## Check the decoded picture and mix

For the four-second target above, export 16:9, 9:16 and 1:1 from the same approved timeline. Layout may change. Timing must survive. Use a distinct source-frame marker, an independently known beat and a caption reference.

- Decode each delivery and check all 120 presentation timestamps, frame identities and caption windows. Expect A on 0–59 and B on 60–119. Compare the lettering with the reference at 360 pixels wide and inspect for collisions. Report the first mismatching frame.
- Correlate a known cue in each 48 kHz channel around sample 96,000. For this fixture allow 48 samples of AAC offset and 0.035 absolute error around the 0.5 amplitude ratio. Report priming or tail padding separately. Compare PCM exactly on lossless runs.
- Reopen and repeat. Reject a one-frame caption slip, duplicated source frame, delayed cue or omitted gain change even if duration matches. Verify that missing inputs preserve both the prior movie and the edit.

These checks specify a future integrated exporter. Passing a library test or a fixture-specific encode cannot establish preview parity.
