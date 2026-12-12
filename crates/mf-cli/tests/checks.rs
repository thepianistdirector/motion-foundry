// SPDX-License-Identifier: AGPL-3.0-only
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/projects")
        .join(name)
}
fn run(p: &Path, args: &[&str], ok: bool) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_mf"))
        .args(args)
        .arg(p)
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.success(), ok, "{text}");
    assert!(!text.is_empty());
    text
}
fn report(p: &Path, args: &[&str], ok: bool) -> Value {
    let s = run(p, args, ok);
    assert_eq!(s.lines().count(), 1);
    assert_eq!(s, run(p, args, ok));
    serde_json::from_str(&s).unwrap()
}

#[test]
fn media_is_relative_to_project_and_recoverable() {
    let root = std::env::temp_dir().join(format!("mf media {}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let p = root.join("demo.json");
    let original = fs::read(fixture("one-minute-story.valid.json")).unwrap();
    fs::write(&p, &original).unwrap();
    let media = root.join("media");
    fs::create_dir(&media).unwrap();
    fs::write(media.join("music.wav"), []).unwrap();
    let args = ["validate", "--check-media", "--json"];
    let result = report(&p, &args, false);
    let diagnostics = result["diagnostics"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 2);
    let text = run(&p, &["validate", "--check-media"], false);
    assert_eq!(text.lines().count(), 2);
    for (d, path) in diagnostics
        .iter()
        .zip(["media/clip_a.mp4", "media/clip_b.mp4"])
    {
        assert_eq!(d["path"], path);
        assert_eq!(d["code"], "missing_media");
        assert!(text.contains(path));
        fs::write(root.join(path), []).unwrap();
    }
    assert_eq!(report(&p, &args, true)["valid"], true);
    assert_eq!(fs::read(&p).unwrap(), original);
    fs::write(&p, b"{").unwrap();
    for cmd in ["validate", "inspect"] {
        assert_eq!(
            report(&p, &[cmd, "--json"], false)["diagnostics"][0]["code"],
            "json"
        );
        assert!(run(&p, &[cmd], false).contains("json"));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn both_views_agree_on_the_story() {
    let p = fixture("one-minute-story.valid.json");
    assert_eq!(
        report(&p, &["validate", "--json"], true),
        json!({"valid":true,"diagnostics":[]})
    );
    assert!(run(&p, &["validate"], true).contains("valid"));
    let v = report(&p, &["inspect", "--json"], true);
    assert_eq!(v["duration_ticks"], 3600000);
    assert_eq!(v["timebase"]["ticks_per_second"], 60000);
    assert_eq!(v["schema_version"], 1);
    assert_eq!(v["tracks"], 2);
    assert_eq!(v["assets"], 3);
    assert_eq!(v["clips"], 3);
    let text = run(&p, &["inspect"], true);
    for fragment in [
        "3600000",
        "60000",
        "schema_version",
        "tracks",
        "clips",
        "assets",
    ] {
        assert!(text.contains(fragment));
    }
}
#[test]
fn rejects_bad_projects_and_unknown_options() {
    for name in [
        "bad-version.schema-invalid.json",
        "float-ticks.schema-invalid.json",
        "unknown-asset.semantic-invalid.json",
        "out-of-bounds-trim.semantic-invalid.json",
        "absent.json",
    ] {
        let p = fixture(name);
        for cmd in ["validate", "inspect"] {
            let v = report(&p, &[cmd, "--json"], false);
            assert_eq!(v["valid"], false);
            let d = &v["diagnostics"][0];
            for key in ["path", "code", "message"] {
                assert!(!d[key].as_str().unwrap().is_empty());
            }
            assert!(run(&p, &[cmd], false).contains(d["code"].as_str().unwrap()));
        }
    }
    let p = fixture("optional-nulls.valid.json");
    run(&p, &["validate"], true);
    for args in [
        ["inspect", "--check-media"],
        ["validate", "--unknown"],
        ["write", "--json"],
    ] {
        run(&p, &args, false);
    }
}

#[test]
fn a_cut_report_shares_only_the_two_selected_timing_ranges() {
    let p = fixture("one-minute-story.valid.json");
    let v = report(
        &p,
        &["inspect", "--json", "--cut", "clip-1", "clip-2"],
        true,
    );
    assert_eq!(
        v,
        json!({
            "format":"mf.cut.v1", "cut_ticks":1800000,"ticks_per_second":60000,
            "frame_rate":{"num":30,"den":1},"ticks_per_frame":2000,
            "outgoing":{"start_ticks":0,"source_in_ticks":0,"source_out_ticks":1800000,"source_duration_ticks":2100000},
            "incoming":{"start_ticks":1800000,"source_in_ticks":120000,"source_out_ticks":1920000,"source_duration_ticks":2100000},
            "transition_ticks":60000
        })
    );
    let text = run(&p, &["inspect", "--cut", "clip-1", "clip-2"], true);
    assert!(text.starts_with("# Cut review"));
    assert!(text.contains("Frame 900"));
    assert!(text.contains("1800000"));
    assert!(text.contains("| Outgoing | 0 | 0 | 1800000 | 2100000 |"));
    for private in [
        "video-1",
        "clip-1",
        "vid-intro",
        "mp4",
        "music",
        "Motion Foundry",
    ] {
        assert!(!text.contains(private));
    }
}

#[test]
fn refuse_non_cuts_and_never_echo_project_content_in_a_failed_cut_report() {
    for (a, b) in [
        ("clip-2", "clip-1"),
        ("clip-1", "music-1"),
        ("private", "clip-2"),
        ("clip-1", "clip-1"),
    ] {
        let v = report(
            &fixture("one-minute-story.valid.json"),
            &["inspect", "--json", "--cut", a, b],
            false,
        );
        assert_eq!(v["diagnostics"][0]["code"], "invalid_cut");
        assert!(!v.to_string().contains(a));
    }
    let v = report(
        &fixture("unknown-asset.semantic-invalid.json"),
        &["inspect", "--json", "--cut", "clip-1", "clip-2"],
        false,
    );
    assert_eq!(v["diagnostics"][0]["code"], "invalid_project");
    assert!(!v.to_string().contains("clip-1"));
    let p = fixture("one-minute-story.valid.json");
    run(&p, &["inspect", "--cut", "clip-1"], false);
    run(&p, &["validate", "--cut", "clip-1", "clip-2"], false);
    run(
        &p,
        &[
            "inspect", "--cut", "clip-1", "clip-2", "--cut", "clip-1", "clip-2",
        ],
        false,
    );
}
