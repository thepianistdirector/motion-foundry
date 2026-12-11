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
        Import("audio-1", shot(0)),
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
