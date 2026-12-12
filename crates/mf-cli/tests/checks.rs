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
    let dir = Temp::create();
    let root = &dir.0;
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

struct Temp(PathBuf);

impl Temp {
    fn create() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("mf media {} {id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("{e}"),
            }
        }
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn story() -> Value {
    serde_json::from_slice(&fs::read(fixture("one-minute-story.valid.json")).unwrap()).unwrap()
}

#[test]
fn positional_structs_are_not_project_objects() {
    let root = Temp::create();
    let p = root.0.join("story.json");
    for (pointer, array, expected) in [
        ("/resolution", json!([1920, 1080]), "$.resolution"),
        (
            "/tracks/0/clips/0/audio",
            json!([1.0, false, 0, 0]),
            "$.tracks[0].clips[0].audio",
        ),
        (
            "/assets/0",
            json!(["vid-intro", "video", "private.mp4", 2100000, null, null]),
            "$.assets[0]",
        ),
        ("/timebase", json!([60000]), "$.timebase"),
    ] {
        let mut v = story();
        *v.pointer_mut(pointer).unwrap() = array;
        fs::write(&p, v.to_string()).unwrap();
        for cmd in ["validate", "inspect"] {
            let d = &report(&p, &[cmd, "--json"], false)["diagnostics"][0];
            assert_eq!(d["path"], expected);
            assert_eq!(d["code"], "expected_object");
        }
        let v = report(
            &p,
            &["inspect", "--cut", "clip-1", "clip-2", "--json"],
            false,
        );
        assert_eq!(v["diagnostics"][0]["code"], "invalid_project");
        assert!(!v.to_string().contains("private"));
    }
}

#[test]
fn selection_operands_are_never_parsed_as_options() {
    let root = Temp::create();
    let p = root.0.join("story.json");
    for id in ["--json", "--"] {
        let mut v = story();
        v["tracks"][0]["clips"][0]["id"] = json!(id);
        v["transitions"][0]["from_clip_id"] = json!(id);
        fs::write(&p, v.to_string()).unwrap();
        assert!(run(&p, &["inspect", "--cut", id, "clip-2"], true).starts_with("# Cut review"));
        assert_eq!(
            report(&p, &["inspect", "--cut", id, "clip-2", "--json"], true)["cut_ticks"],
            1800000
        );
    }
}

#[test]
fn clip_diagnostics_point_to_the_field_to_fix() {
    for (file, code, path) in [
        (
            "unknown-asset.semantic-invalid.json",
            "unknown_asset",
            "$.tracks[0].clips[1].asset_id",
        ),
        (
            "out-of-bounds-trim.semantic-invalid.json",
            "source_out_of_bounds",
            "$.tracks[0].clips[0].source_out_ticks",
        ),
    ] {
        let v = report(&fixture(file), &["validate", "--json"], false);
        assert_eq!(v["diagnostics"][0]["code"], code);
        assert_eq!(v["diagnostics"][0]["path"], path);
    }
}

#[test]
fn enum_kinds_require_schema_strings_even_when_serde_accepts_an_object() {
    let root = Temp::create();
    let p = root.0.join("story.json");
    for (field, path) in [
        ("/assets/0/kind", "$.assets[0].kind"),
        ("/tracks/0/kind", "$.tracks[0].kind"),
        ("/transitions/0/kind", "$.transitions[0].kind"),
    ] {
        let mut v = story();
        let name = v.pointer(field).unwrap().as_str().unwrap().to_owned();
        *v.pointer_mut(field).unwrap() = json!({(name):null});
        fs::write(&p, v.to_string()).unwrap();
        for cmd in ["validate", "inspect"] {
            let d = &report(&p, &[cmd, "--json"], false)["diagnostics"][0];
            assert_eq!(d["code"], "invalid_enum");
            assert_eq!(d["path"], path);
            assert!(run(&p, &[cmd], false).contains(path));
        }
        let err = report(
            &p,
            &["inspect", "--json", "--cut", "clip-1", "clip-2"],
            false,
        );
        assert_eq!(err["diagnostics"][0]["code"], "invalid_project");
        let text = run(&p, &["inspect", "--cut", "clip-1", "clip-2"], false);
        assert!(text.contains("invalid_project") && !text.contains(path));
    }
}

#[test]
fn invalid_clip_ids_are_not_reported_as_missing_assets() {
    let root = Temp::create();
    let p = root.0.join("broken.json");
    for (id, code, message) in [
        ("clip-1", "duplicate_clip_id", "duplicate clip id"),
        ("", "empty_clip_id", "empty id"),
        ("  ", "empty_clip_id", "empty id"),
    ] {
        let mut v = story();
        let c = &mut v["tracks"][1]["clips"][0];
        c["id"] = json!(id);
        c["asset_id"] = json!("missing");
        fs::write(&p, v.to_string()).unwrap();
        let result = report(&p, &["validate", "--json"], false);
        let ds = result["diagnostics"].as_array().unwrap();
        assert_eq!(ds.len(), 1);
        assert_eq!(ds[0]["code"], code);
        assert_eq!(ds[0]["path"], "$.tracks[1].clips[0].id");
        assert!(ds[0]["message"].as_str().unwrap().contains(message));
    }
}

#[test]
fn compound_failures_retain_one_diagnostic_per_validator_error() {
    let root = Temp::create();
    let p = root.0.join("broken.json");
    let mut v = story();
    v["transitions"] = json!([]);
    for i in [0, 1] {
        v["tracks"][0]["clips"][i]["asset_id"] = json!("gone");
    }
    for other in [false, true] {
        if other {
            v["name"] = json!("");
        }
        fs::write(&p, v.to_string()).unwrap();
        let result = report(&p, &["validate", "--json"], false);
        let ds = result["diagnostics"].as_array().unwrap();
        assert_eq!(ds.len(), 2 + usize::from(other));
        for i in [0, 1] {
            let path = format!("$.tracks[0].clips[{i}].asset_id");
            assert!(ds
                .iter()
                .any(|d| d["code"] == "unknown_asset" && d["path"] == path));
        }
        if other {
            assert!(ds
                .iter()
                .any(|d| d["message"].as_str().unwrap().contains("name")));
        }
    }
}
