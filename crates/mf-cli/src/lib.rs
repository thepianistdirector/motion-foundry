// SPDX-License-Identifier: AGPL-3.0-only
//! Read-only inspection for callers that need to share timing without
//! disclosing source paths, names, plugin parameters or unrelated tracks.

use mf_project::{Clip, Project, TrackKind};
use serde_json::{json, Value};

/// Safe to return without exposing the input. Use local validation for details.
#[derive(Debug, PartialEq, Eq)]
pub enum CutError {
    InvalidProject,
    NotAdjacent,
}

/// Experimental timing projection for the offline review example.
/// Select two clips by playback order. Report exact timing even when an
/// existing cut is off grid. A candidate still needs timeline validation.
/// This projection is neither a revision identifier nor permission to edit.
pub fn inspect_cut(project: &Project, left: &str, right: &str) -> Result<Value, CutError> {
    project.validate().map_err(|_| CutError::InvalidProject)?;
    let step = project
        .timebase
        .ticks_per_frame(project.frame_rate)
        .map_err(|_| CutError::InvalidProject)?;
    let (a, b) = project
        .tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Video)
        .find_map(|track| {
            let a = track.clips.iter().find(|c| c.id == left)?;
            let b = track.clips.iter().find(|c| c.id == right)?;
            (a.timeline_end_ticks() == Some(b.timeline_start_ticks)).then_some((a, b))
        })
        .ok_or(CutError::NotAdjacent)?;
    let range = |c: &Clip| -> Result<Value, CutError> {
        let asset = project
            .assets
            .iter()
            .find(|a| a.id == c.asset_id)
            .ok_or(CutError::InvalidProject)?;
        Ok(json!({
            "start_ticks": c.timeline_start_ticks,
            "source_in_ticks": c.source_in_ticks,
            "source_out_ticks": c.source_out_ticks,
            "source_duration_ticks": asset.duration_ticks
        }))
    };
    let transition = project
        .transitions
        .iter()
        .find(|t| t.from_clip_id == left && t.to_clip_id == right)
        .map_or(0, |t| t.duration_ticks);
    Ok(json!({
        "format":"mf.cut.v1",
        "frame_rate":project.frame_rate,
        "ticks_per_second":project.timebase.ticks_per_second,
        "ticks_per_frame":step,
        "cut_ticks":b.timeline_start_ticks,
        "outgoing":range(a)?,
        "incoming":range(b)?,
        "transition_ticks":transition
    }))
}
