// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

const STORY: &str = include_str!("../../../fixtures/projects/one-minute-story.valid.json");

fn story() -> Project {
    Project::from_json_str(STORY).expect("valid fixture parses")
}

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/projects")
}

/// A fresh, empty directory under the OS temp dir (no extra dependency).
fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mf-project-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn errors_of(project: &Project) -> Vec<String> {
    match project.validate() {
        Ok(()) => Vec::new(),
        Err(ProjectError::Validation(errors)) => errors,
        Err(other) => panic!("unexpected error kind: {other}"),
    }
}

fn assert_rejected(project: &Project, needle: &str) {
    let errors = errors_of(project);
    assert!(
        errors.iter().any(|e| e.contains(needle)),
        "expected an error containing {needle:?}, got {errors:?}"
    );
}

#[test]
fn one_minute_story_is_valid_and_sixty_seconds_long() {
    let p = story();
    assert_eq!(errors_of(&p), Vec::<String>::new());
    assert_eq!(
        p.total_duration_ticks(),
        60 * u64::from(DEFAULT_TICKS_PER_SECOND)
    );
}

#[test]
fn canonical_serialization_reproduces_the_fixture_byte_for_byte() {
    assert_eq!(story().to_json_string_pretty().unwrap(), STORY);
}

#[test]
fn every_fixture_matches_its_name() {
    let mut seen = 0;
    for entry in fs::read_dir(fixtures_dir()).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !name.ends_with(".json") {
            continue;
        }
        seen += 1;
        let outcome = Project::load_from_path(&path).and_then(|p| p.validate());
        if name.ends_with(".valid.json") {
            assert!(outcome.is_ok(), "{name} should be valid: {outcome:?}");
        } else if name.ends_with(".schema-invalid.json") {
            assert!(outcome.is_err(), "{name} should be rejected");
        } else if name.ends_with(".semantic-invalid.json") {
            // Must parse (schema and serde agree) and fail only in validate().
            let project = Project::load_from_path(&path)
                .unwrap_or_else(|e| panic!("{name} must parse, got {e}"));
            assert!(
                matches!(project.validate(), Err(ProjectError::Validation(_))),
                "{name} should fail validation"
            );
        } else {
            panic!("fixture {name} must end in .valid.json, .schema-invalid.json or .semantic-invalid.json");
        }
    }
    assert!(seen >= 6, "expected at least 6 fixtures, found {seen}");
}

#[test]
fn atomic_save_and_reopen_round_trip_everything() {
    let dir = scratch_dir("roundtrip");
    let path = dir.join("story.mfproj.json");
    let project = story();
    project.save_atomic(&path).unwrap();
    let reopened = Project::load_from_path(&path).unwrap();
    assert_eq!(reopened, project);
    assert_eq!(fs::read_to_string(&path).unwrap(), STORY);
    // Saving again over an existing file works and leaves no temp files.
    reopened.save_atomic(&path).unwrap();
    let names: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["story.mfproj.json".to_string()]);
}

#[test]
fn failed_save_leaves_existing_file_untouched() {
    let dir = scratch_dir("failsave");
    let path = dir.join("story.mfproj.json");
    story().save_atomic(&path).unwrap();
    let before = fs::read(&path).unwrap();

    let mut invalid = story();
    invalid.schema_version = 2;
    assert!(matches!(
        invalid.save_atomic(&path),
        Err(ProjectError::Validation(_))
    ));
    // An I/O failure (destination is a directory) also leaves no debris.
    let as_dir = dir.join("taken");
    fs::create_dir(&as_dir).unwrap();
    fs::write(as_dir.join("keep"), b"x").unwrap();
    assert!(matches!(
        story().save_atomic(&as_dir),
        Err(ProjectError::Io(_))
    ));

    assert_eq!(fs::read(&path).unwrap(), before);
    let mut names: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        vec!["story.mfproj.json".to_string(), "taken".to_string()]
    );
}

#[test]
fn missing_media_is_reported_per_asset_without_touching_the_edit() {
    let dir = scratch_dir("media");
    fs::create_dir_all(dir.join("media/clip_b.mp4")).unwrap(); // a directory, not a file
    fs::write(dir.join("media/clip_a.mp4"), b"placeholder").unwrap();
    let path = dir.join("story.mfproj.json");
    story().save_atomic(&path).unwrap();

    let reopened = Project::load_from_path(&path).unwrap();
    let diags = reopened.check_media(&dir);
    let statuses: Vec<_> = diags
        .iter()
        .map(|d| (d.asset_id.as_str(), d.status))
        .collect();
    assert_eq!(
        statuses,
        vec![
            ("vid-intro", MediaStatus::Available),
            ("vid-demo", MediaStatus::NotAFile),
            ("aud-bed", MediaStatus::Missing),
        ]
    );
    assert_eq!(diags[2].resolved_path, dir.join("media/music.wav"));
    assert_eq!(reopened, story());
    assert_eq!(fs::read_to_string(&path).unwrap(), STORY);
}

#[test]
fn rejects_unsupported_version_and_incompatible_frame_rate() {
    let mut p = story();
    p.schema_version = 99;
    p.frame_rate = FrameRate {
        num: 24_000,
        den: 1_001,
    };
    assert_rejected(&p, "unsupported schema_version 99");
    assert_rejected(&p, "does not divide timebase");
}

#[test]
fn rejects_trims_outside_the_source_and_inverted_trims() {
    let mut p = story();
    p.tracks[0].clips[0].source_out_ticks = p.assets[0].duration_ticks + 1;
    p.tracks[0].clips[1].source_in_ticks = p.tracks[0].clips[1].source_out_ticks;
    assert_rejected(&p, "exceeds asset 'vid-intro' duration");
    assert_rejected(
        &p,
        "clip 'clip-2' must have source_out_ticks > source_in_ticks",
    );
}

#[test]
fn rejects_unknown_assets_and_wrong_track_kind() {
    let mut p = story();
    p.tracks[0].clips[1].asset_id = "nope".to_string();
    p.tracks[0].clips[0].asset_id = "aud-bed".to_string();
    assert_rejected(&p, "clip 'clip-2' references unknown asset 'nope'");
    assert_rejected(&p, "puts Audio asset 'aud-bed' on Video track 'video-1'");
}

#[test]
fn rejects_overlapping_clips_on_one_track() {
    let mut p = story();
    p.tracks[0].clips[1].timeline_start_ticks -= 1;
    p.transitions.clear();
    assert_rejected(&p, "clips 'clip-1' and 'clip-2' overlap on track 'video-1'");
}

#[test]
fn rejects_duplicate_ids() {
    let mut p = story();
    p.assets.push(p.assets[0].clone());
    p.tracks.push(p.tracks[1].clone());
    assert_rejected(&p, "duplicate asset id 'vid-intro'");
    assert_rejected(&p, "duplicate track id 'audio-1'");
    assert_rejected(&p, "duplicate clip id 'music-1'");
}

#[test]
fn rejects_fades_longer_than_the_clip_and_bad_gain() {
    let mut p = story();
    let clip = &mut p.tracks[1].clips[0];
    clip.audio.fade_in_ticks = clip.duration_ticks();
    clip.audio.fade_out_ticks = 1;
    clip.audio.volume = f64::NAN;
    p.audio_master.volume = -0.5;
    assert_rejected(&p, "clip 'music-1' audio fades together exceed");
    assert_rejected(&p, "clip 'music-1' audio.volume must be finite");
    assert_rejected(&p, "audio_master.volume must be finite");
}

#[test]
fn crossfade_is_centred_on_the_cut_and_needs_handles_on_both_sides() {
    let tr = &story().transitions[0];
    assert_eq!(
        (tr.ticks_before_cut(), tr.ticks_after_cut()),
        (30_000, 30_000)
    );
    let odd = Transition {
        duration_ticks: 3,
        ..tr.clone()
    };
    assert_eq!((odd.ticks_before_cut(), odd.ticks_after_cut()), (1, 2));

    // Incoming clip starts at its source start: no head handle.
    let mut p = story();
    p.tracks[0].clips[1].source_in_ticks = 0;
    p.tracks[0].clips[1].source_out_ticks = 1_800_000;
    assert_rejected(
        &p,
        "needs 30000 ticks of head handle before clip 'clip-2' but its source has 0",
    );

    // Outgoing clip runs to its source end: no tail handle.
    let mut p = story();
    p.assets[0].duration_ticks = p.tracks[0].clips[0].source_out_ticks;
    assert_rejected(
        &p,
        "needs 30000 ticks of tail handle after clip 'clip-1' but its source has 0",
    );

    // Exactly enough handle is fine.
    let mut p = story();
    p.tracks[0].clips[1].source_in_ticks = 30_000;
    p.tracks[0].clips[1].source_out_ticks = 1_830_000;
    p.assets[0].duration_ticks = 1_830_000;
    assert_eq!(errors_of(&p), Vec::<String>::new());
}

#[test]
fn crossfade_must_join_adjacent_clips_on_one_video_track() {
    let mut p = story();
    p.tracks[0].clips[1].timeline_start_ticks += 1;
    assert_rejected(
        &p,
        "needs clip 'clip-1' to end exactly where clip 'clip-2' starts",
    );

    let mut p = story();
    p.transitions[0].to_clip_id = "music-1".to_string();
    assert_rejected(&p, "must join two clips on the same video track");

    let mut p = story();
    p.transitions[0].to_clip_id = "clip-1".to_string();
    assert_rejected(&p, "cannot connect clip 'clip-1' to itself");

    let mut p = story();
    p.transitions[0].from_clip_id = "ghost".to_string();
    assert_rejected(&p, "unknown from_clip_id 'ghost'");

    let mut p = story();
    let mut second = p.transitions[0].clone();
    second.id = "xfade-2".to_string();
    p.transitions.push(second);
    assert_rejected(
        &p,
        "clip 'clip-1' is the outgoing side of more than one transition",
    );
    assert_rejected(
        &p,
        "clip 'clip-2' is the incoming side of more than one transition",
    );
}

#[test]
fn rejects_ticks_beyond_the_javascript_safe_range() {
    let mut p = story();
    p.titles[0].start_ticks = MAX_TICKS;
    p.tracks[1].clips[0].timeline_start_ticks = MAX_TICKS;
    assert_rejected(&p, "title 'title-1' ends past the maximum tick");
    assert_rejected(&p, "clip 'music-1' ends past the maximum tick");

    let mut p = story();
    p.assets[2].duration_ticks = MAX_TICKS + 1;
    assert_rejected(&p, "asset 'aud-bed' duration_ticks");
}

#[test]
fn rejects_malformed_sha256() {
    let mut p = story();
    p.assets[0].sha256 = Some("ABC".to_string());
    assert_rejected(
        &p,
        "asset 'vid-intro' sha256 must be 64 lowercase hex characters",
    );
    p.assets[0].sha256 = Some("a".repeat(64));
    assert_eq!(errors_of(&p), Vec::<String>::new());
}

#[test]
fn unknown_fields_and_negative_ticks_fail_to_parse() {
    let extra = STORY.replacen("\"name\":", "\"seconds\": 1.5,\n  \"name\":", 1);
    assert!(matches!(
        Project::from_json_str(&extra),
        Err(ProjectError::Json(_))
    ));
    let negative = STORY.replacen("\"source_in_ticks\": 120000", "\"source_in_ticks\": -1", 1);
    assert_ne!(negative, STORY);
    assert!(matches!(
        Project::from_json_str(&negative),
        Err(ProjectError::Json(_))
    ));
}

#[test]
fn track_kinds_accept_the_right_media() {
    assert!(TrackKind::Video.accepts(MediaKind::Video));
    assert!(TrackKind::Video.accepts(MediaKind::Image));
    assert!(!TrackKind::Video.accepts(MediaKind::Audio));
    assert!(TrackKind::Audio.accepts(MediaKind::Audio));
    assert!(TrackKind::Audio.accepts(MediaKind::Video));
    assert!(!TrackKind::Audio.accepts(MediaKind::Image));
}

#[test]
fn a_clip_cannot_be_shared_by_overlapping_transitions() {
    // A -> B -> C where B (60,000 ticks) is the incoming side of T1 and the
    // outgoing side of T2; each 100,000-tick crossfade takes 50,000 ticks of
    // B, so all three clips would play at once for 40,000 ticks.
    let mut p = story();
    let track = &mut p.tracks[0];
    track.clips[1].source_out_ticks = track.clips[1].source_in_ticks + 60_000;
    let c_start = track.clips[1].timeline_end_ticks().unwrap();
    track.clips.push(Clip {
        id: "clip-3".to_string(),
        asset_id: "vid-intro".to_string(),
        timeline_start_ticks: c_start,
        source_in_ticks: 100_000,
        source_out_ticks: 400_000,
        audio: ClipAudio::default(),
    });
    p.tracks[1].clips[0].source_out_ticks = 400_000;
    p.tracks[1].clips[0].audio.fade_out_ticks = 0;
    p.transitions[0].duration_ticks = 100_000;
    p.transitions.push(Transition {
        id: "xfade-2".to_string(),
        kind: TransitionKind::Crossfade,
        from_clip_id: "clip-2".to_string(),
        to_clip_id: "clip-3".to_string(),
        duration_ticks: 100_000,
    });
    assert_rejected(&p, "clip 'clip-2' is too short for its two transitions");

    // Shorter crossfades that fit inside B are fine.
    p.transitions[0].duration_ticks = 60_000;
    p.transitions[1].duration_ticks = 60_000;
    assert_eq!(errors_of(&p), Vec::<String>::new());
}

#[test]
fn rejects_an_empty_license() {
    let mut p = story();
    p.assets[0].license = Some(String::new());
    assert_rejected(&p, "asset 'vid-intro' license must not be empty");
}

#[test]
fn replace_never_removes_a_temp_file_it_did_not_create() {
    let dir = scratch_dir("tmpclash");
    let tmp = dir.join(".story.mfproj.json.clash.tmp");
    fs::write(&tmp, b"another save in flight").unwrap();
    let dest = dir.join("story.mfproj.json");
    let err = replace_atomically(&tmp, &dest, &dir, b"mine").unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(&tmp).unwrap(), b"another save in flight");
    assert!(!dest.exists());
}

#[cfg(unix)]
#[test]
fn save_keeps_the_existing_file_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch_dir("perms");
    let path = dir.join("story.mfproj.json");
    story().save_atomic(&path).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    story().save_atomic(&path).unwrap();
    let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "mode was {mode:o}");
}

#[cfg(unix)]
#[test]
fn media_behind_an_unreadable_directory_is_inaccessible_not_missing() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch_dir("noaccess");
    let media = dir.join("media");
    fs::create_dir_all(&media).unwrap();
    fs::write(media.join("clip_a.mp4"), b"x").unwrap();
    fs::set_permissions(&media, fs::Permissions::from_mode(0o000)).unwrap();
    let enforced = fs::metadata(media.join("clip_a.mp4")).is_err();
    let diags = story().check_media(&dir);
    fs::set_permissions(&media, fs::Permissions::from_mode(0o755)).unwrap();
    if !enforced {
        return; // running as root: directory permissions are not enforced
    }
    assert_eq!(diags[0].status, MediaStatus::Inaccessible);
    assert_eq!(diags[2].status, MediaStatus::Inaccessible);
}

#[cfg(unix)]
#[test]
fn save_fails_cleanly_when_the_destination_cannot_be_inspected() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch_dir("uninspectable");
    let locked = dir.join("locked");
    fs::create_dir(&locked).unwrap();
    fs::write(locked.join("real.mfproj.json"), b"original").unwrap();
    let link = dir.join("story.mfproj.json");
    std::os::unix::fs::symlink(locked.join("real.mfproj.json"), &link).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    let enforced = fs::metadata(&link).is_err();
    let result = story().save_atomic(&link);
    let link_survives = fs::symlink_metadata(&link)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false);
    let mut names: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    if !enforced {
        return; // running as root: directory permissions are not enforced
    }
    assert!(matches!(result, Err(ProjectError::Io(_))), "{result:?}");
    assert!(link_survives, "the symlink was replaced by a regular file");
    assert_eq!(
        names,
        vec!["locked".to_string(), "story.mfproj.json".to_string()]
    );
    assert_eq!(
        fs::read(locked.join("real.mfproj.json")).unwrap(),
        b"original"
    );
}
