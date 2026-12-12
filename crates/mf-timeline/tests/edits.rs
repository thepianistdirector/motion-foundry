// SPDX-License-Identifier: AGPL-3.0-only
use mf_project::{Clip, Project};
use mf_timeline::{Edge, Edit::*, Timeline};

fn story() -> Project {
    Project::from_json_str(include_str!(
        "../../../fixtures/projects/one-minute-story.valid.json"
    ))
    .unwrap()
}
fn bytes(t: &Timeline) -> String {
    t.project().to_json_string_pretty().unwrap()
}
fn shot(start: u64) -> Clip {
    Clip {
        id: "new".into(),
        asset_id: "vid-intro".into(),
        timeline_start_ticks: start,
        source_in_ticks: 0,
        source_out_ticks: 12000,
        audio: Default::default(),
    }
}
#[test]
fn invalid_commands_are_atomic_and_preserve_redo() {
    let mut t = Timeline::new(story()).unwrap();
    let before = bytes(&t);
    t.apply(Delete("clip-1")).unwrap();
    assert!(t.undo());
    for bad in [
        Split("clip-1", 0, "r"),
        Split("clip-1", 1800000, "r"),
        Split("clip-2", u64::MAX, "r"),
        Split("clip-1", 900000, "clip-2"),
        Trim("clip-2", 500, 500),
        Trim("clip-2", 0, 2100001),
        Import("video-1", shot(0)),
        Import(
            "video-1",
            Clip {
                asset_id: "missing".into(),
                ..shot(4000000)
            },
        ),
        Move("clip-2", 0),
        Delete("missing"),
        Trim("clip-1", 1, 0),
        Split("music-1", 5, "mid"),
    ] {
        assert!(t.apply(bad).is_err());
        assert_eq!(bytes(&t), before);
        assert!(!t.undo());
    }
    assert!(t.redo());
    assert!(t.project().transitions.is_empty());
}
#[test]
fn redo_every_step_and_branch_after_undo() {
    let mut t = Timeline::new(story()).unwrap();
    let mut states = vec![bytes(&t)];
    for e in [
        Import("video-1", shot(4000000)),
        Trim("new", 100, 10100),
        Split("new", 4004000, "r"),
        Move("new", 5000010),
        Snap("new", Edge::Start, None, 10),
        Delete("clip-1"),
    ] {
        t.apply(e).unwrap();
        t.project().validate().unwrap();
        states.push(bytes(&t));
    }
    let clips = &t.project().tracks[0].clips;
    assert_eq!(clips[1].id, "r");
    assert_eq!(clips[1].source_in_ticks, 4100);
    assert_eq!(clips[2].timeline_start_ticks, 5000000);
    for s in states.iter().rev().skip(1) {
        assert!(t.undo());
        assert_eq!(bytes(&t), *s);
    }
    for s in states.iter().skip(1) {
        assert!(t.redo());
        assert_eq!(bytes(&t), *s);
    }
    assert!(!t.redo());
    assert!(t.undo());
    t.apply(Delete("clip-2")).unwrap();
    assert!(!t.redo());
}
#[test]
fn splits_keep_outer_fades_and_transitions() {
    let mut t = Timeline::new(story()).unwrap();
    t.apply(Split("clip-1", 600000, "tail")).unwrap();
    assert_eq!(t.project().transitions[0].from_clip_id, "tail");
    t.apply(Split("music-1", 600000, "bed")).unwrap();
    let c = &t.project().tracks[1].clips;
    assert_eq!(
        (c[0].audio.fade_in_ticks, c[0].audio.fade_out_ticks),
        (60000, 0)
    );
    assert_eq!(
        (c[1].audio.fade_in_ticks, c[1].audio.fade_out_ticks),
        (0, 120000)
    );
    t.apply(Move("tail", 4000000)).unwrap();
    assert!(t.project().transitions.is_empty());
}
#[test]
fn magnetic_edges_include_tolerance_and_ignore_the_moving_clip() {
    let mut t = Timeline::new(story()).unwrap();
    t.apply(Import("video-1", shot(4000011))).unwrap();
    assert!(!t.apply(Snap("new", Edge::Start, None, 10)).unwrap());
    assert!(t
        .apply(Snap("new", Edge::Start, Some(4000008), 11))
        .unwrap());
    assert_eq!(t.project().tracks[0].clips[2].timeline_start_ticks, 4000008);
    t.apply(Snap("new", Edge::End, None, 8)).unwrap();
    assert_eq!(t.project().tracks[0].clips[2].timeline_start_ticks, 4000000);
    t.apply(Move("new", 3600003)).unwrap();
    t.apply(Snap("new", Edge::Start, None, 3)).unwrap();
    assert_eq!(t.project().tracks[0].clips[2].timeline_start_ticks, 3600000);
    assert!(t.undo());
    assert_eq!(t.project().tracks[0].clips[2].timeline_start_ticks, 3600003);
}

#[test]
fn nearest_non_frame_edge_and_earlier_tie_win() {
    let mut t = Timeline::new(story()).unwrap();
    t.apply(Import("video-1", shot(4000170))).unwrap();
    let mut next = shot(4012180);
    next.id = "later".into();
    t.apply(Import("video-1", next)).unwrap();
    t.apply(Snap("later", Edge::Start, Some(4012190), 10))
        .unwrap();
    assert_eq!(t.project().tracks[0].clips[3].timeline_start_ticks, 4012170);
}

#[test]
fn audition_rolls_without_touching_the_mix_or_the_original() {
    let mut p = story();
    p.resolution.width = 3840;
    p.resolution.height = 2160;
    // Track storage order is not necessarily playback order.
    p.tracks[0].clips.reverse();
    let mut t = Timeline::new(p.clone()).unwrap();
    let early = t.preview(Roll("clip-1", "clip-2", 1798000)).unwrap();
    let late = t.preview(Roll("clip-1", "clip-2", 1802000)).unwrap();
    assert_eq!(t.project(), &p);
    let clips = &early.project().tracks[0].clips;
    assert_eq!(clips[1].source_out_ticks, 1798000);
    assert_eq!(clips[0].source_in_ticks, 118000);
    assert_eq!(clips[0].timeline_start_ticks, 1798000);
    assert_eq!(clips[0].timeline_end_ticks(), Some(3600000));
    let expected = early.project().to_json_string_pretty().unwrap();
    assert!(t.accept(early).unwrap());
    assert!(t.accept(late).is_err());
    assert_eq!(bytes(&t), expected);
    assert_eq!(t.project().tracks[1], p.tracks[1]);
    assert_eq!(t.project().transitions, p.transitions);
    assert!(t.undo());
    assert_eq!(bytes(&t), p.to_json_string_pretty().unwrap());
    assert!(t.redo());
    assert_eq!(bytes(&t), expected);
}

#[test]
fn manual_edits_and_history_navigation_expire_suggestions() {
    let mut t = Timeline::new(story()).unwrap();
    let suggest = |t: &Timeline| t.preview(Roll("clip-1", "clip-2", 1802000)).unwrap();
    let old = suggest(&t);
    let same_bytes = suggest(&t);
    let foreign = suggest(&Timeline::new(story()).unwrap());
    assert!(t.accept(foreign).is_err());
    t.apply(Split("music-1", 120000, "beat")).unwrap();
    let manual = bytes(&t);
    assert!(t.accept(old).is_err());
    assert_eq!(bytes(&t), manual);
    assert!(t.undo());
    assert!(t.accept(same_bytes).is_err());
    let before_redo = suggest(&t);
    assert!(t.redo());
    assert!(t.accept(before_redo).is_err());
    assert_eq!(bytes(&t), manual);
}

#[test]
fn invalid_handles_and_off_frame_rolls_cannot_disturb_a_pending_choice() {
    let mut t = Timeline::new(story()).unwrap();
    let proposal = t.preview(Roll("clip-1", "clip-2", 1802000)).unwrap();
    for at in [0, 1690000, 1800001, 2080000, 3600000, u64::MAX] {
        assert!(t.apply(Roll("clip-1", "clip-2", at)).is_err());
    }
    assert!(t.apply(Roll("clip-1", "music-1", 1800000)).is_err());
    assert!(!t.apply(Roll("clip-1", "clip-2", 1800000)).unwrap());
    assert!(t.accept(proposal).unwrap());
}

#[test]
fn a_worker_can_finish_after_the_human_has_made_a_cut() {
    let mut t = Timeline::new(story()).unwrap();
    let snapshot = t.snapshot();
    t.apply(Split("clip-1", 600000, "new")).unwrap();
    let late = std::thread::spawn(move || snapshot.preview(Roll("clip-1", "clip-2", 1802000)))
        .join()
        .unwrap()
        .unwrap();
    assert!(t.accept(late).is_err());
    assert!(t.undo());
    assert_eq!(t.project(), &story());
}

#[test]
fn snap_after_a_trim_keeps_the_opposite_edge_fixed() {
    let mut p = story();
    p.transitions.clear();
    let mut t = Timeline::new(p).unwrap();
    t.apply(Trim("clip-1", 0, 1799999)).unwrap();
    let before = bytes(&t);
    assert!(t.apply(SnapTrim("clip-1", Edge::End, None, 1)).unwrap());
    let c = &t.project().tracks[0].clips[0];
    assert_eq!(
        (
            c.timeline_start_ticks,
            c.source_in_ticks,
            c.source_out_ticks
        ),
        (0, 0, 1800000)
    );
    assert!(t.undo());
    assert_eq!(bytes(&t), before);
}

#[test]
fn a_sound_only_asset_cannot_be_placed_on_an_empty_video_range() {
    let mut t = Timeline::new(story()).unwrap();
    let before = bytes(&t);
    let err = t
        .apply(Import(
            "video-1",
            Clip {
                asset_id: "aud-bed".into(),
                ..shot(4000000)
            },
        ))
        .unwrap_err();
    assert!(err
        .to_string()
        .contains("Audio asset 'aud-bed' on Video track"));
    assert_eq!(bytes(&t), before);
}

#[test]
fn snapped_start_moves_source_in_and_checks_handles_atomically() {
    let mut p = story();
    p.transitions.clear();
    p.tracks[0].clips[1].timeline_start_ticks += 1;
    let mut t = Timeline::new(p).unwrap();
    assert!(!t.apply(SnapTrim("clip-2", Edge::Start, None, 0)).unwrap());
    assert!(t.apply(SnapTrim("clip-2", Edge::Start, None, 1)).unwrap());
    let c = &t.project().tracks[0].clips[1];
    assert_eq!(
        (
            c.timeline_start_ticks,
            c.source_in_ticks,
            c.timeline_end_ticks()
        ),
        (1800000, 119999, Some(3600001))
    );
    t.apply(Import("video-1", shot(4000001))).unwrap();
    let before = bytes(&t);
    assert!(t.apply(SnapTrim("new", Edge::Start, None, 1)).is_err());
    assert_eq!(bytes(&t), before);
}

#[test]
fn trim_and_snap_preserves_a_crossfade_in_one_undo_step() {
    let mut t = Timeline::new(story()).unwrap();
    let before = bytes(&t);
    let transition = t.project().transitions.clone();
    assert!(!transition.is_empty());
    assert!(t.apply(Trim("clip-1", 10, 1800009)).is_err());
    assert_eq!(bytes(&t), before);
    let proposed = |source_out, tolerance| TrimAndSnap {
        id: "clip-1",
        source_in: 10,
        source_out,
        edge: Edge::End,
        playhead: None,
        tolerance,
    };
    for refused in [
        proposed(1800009, 0),
        proposed(10, 1),
        proposed(u64::MAX, u64::MAX),
    ] {
        assert!(t.apply(refused).is_err());
        assert_eq!(bytes(&t), before);
    }
    let preview = t.preview(proposed(1800009, 1)).unwrap();
    assert_eq!(bytes(&t), before);
    assert!(t.accept(preview).unwrap());
    let c = &t.project().tracks[0].clips[0];
    assert_eq!(
        (
            c.source_in_ticks,
            c.source_out_ticks,
            c.timeline_end_ticks()
        ),
        (10, 1800010, Some(1800000))
    );
    assert_eq!(t.project().transitions, transition);
    let after = bytes(&t);
    assert!(t.undo());
    assert_eq!(bytes(&t), before);
    assert!(!t.undo());
    assert!(t.redo());
    assert_eq!(bytes(&t), after);
}

#[test]
fn trim_and_snap_start_keeps_the_trimmed_end_and_rejects_source_underflow() {
    let mut t = Timeline::new(story()).unwrap();
    t.apply(Import("video-1", shot(4000001))).unwrap();
    let before = bytes(&t);
    let trim = |source_in| TrimAndSnap {
        id: "new",
        source_in,
        source_out: 11000,
        edge: Edge::Start,
        playhead: None,
        tolerance: 1,
    };
    assert!(t.apply(trim(0)).is_err());
    assert_eq!(bytes(&t), before);
    assert!(t.apply(trim(10)).unwrap());
    let clip = t.project().tracks[0].clips.last().unwrap();
    assert_eq!(
        (clip.timeline_start_ticks, clip.source_in_ticks),
        (4000000, 9)
    );
    assert_eq!(clip.source_out_ticks, 11000);
    assert_eq!(clip.timeline_end_ticks(), Some(4010991));
    assert!(t.undo());
    assert_eq!(bytes(&t), before);
}
