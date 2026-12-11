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
