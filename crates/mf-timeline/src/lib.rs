// SPDX-License-Identifier: AGPL-3.0-only
//! Reversible edits in project ticks. History belongs to this session.
//! Each undo step keeps a full project in memory for this session.
//! Roll and preview are experimental tools for auditioning a cut.
//! Every operation validates a private candidate before publishing it.
use mf_project::{Clip, Project, ProjectError, TrackKind, MAX_TICKS};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub enum Edge {
    Start,
    End,
}

pub enum Edit<'a> {
    /// Track id and a fully specified clip referencing an existing asset.
    Import(&'a str, Clip),
    /// Clip id and half-open source range. Keep the timeline start fixed.
    Trim(&'a str, u64, u64),
    /// Trim a source range and snap the requested edge in one edit.
    /// Check transition adjacency only after resolving the snap.
    TrimAndSnap {
        id: &'a str,
        source_in: u64,
        source_out: u64,
        edge: Edge,
        playhead: Option<u64>,
        tolerance: u64,
    },
    /// Roll a cut between two touching video clips to an absolute frame
    /// boundary. Keep both outer edges and all other tracks fixed.
    Roll(&'a str, &'a str, u64),
    /// Clip id, absolute timeline tick and new right-hand id.
    Split(&'a str, u64, &'a str),
    /// Reorder on the same track by moving to an absolute start tick.
    /// Moving or deleting a clip removes transitions attached to it.
    Move(&'a str, u64),
    Delete(&'a str),
    /// Slide the whole clip to align one edge, preserving the trim.
    /// Optional playhead and inclusive tolerance are in ticks.
    Snap(&'a str, Edge, Option<u64>, u64),
    /// Snap a trim handle, keeping the opposite edge fixed. A start
    /// trim also adjusts source in to keep the same material in sync.
    SnapTrim(&'a str, Edge, Option<u64>, u64),
}

/// Capture before starting analysis. The editor can keep working while a
/// worker prepares multiple independent suggestions against this revision.
#[derive(Clone)]
pub struct Snapshot {
    project: Arc<Project>,
    revision: Arc<()>,
}

/// An immutable candidate. Drop it to reject the edit.
pub struct Preview {
    project: Project,
    revision: Arc<()>,
}

impl Preview {
    pub fn project(&self) -> &Project {
        &self.project
    }
}

impl Snapshot {
    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn preview(&self, edit: Edit<'_>) -> Result<Preview, ProjectError> {
        let mut project = self.project().clone();
        edit.run(&mut project)?;
        project.validate()?;
        Ok(Preview {
            project,
            revision: self.revision.clone(),
        })
    }
}

pub struct Timeline {
    current: Snapshot,
    past: Vec<Arc<Project>>,
    future: Vec<Arc<Project>>,
}

impl Timeline {
    pub fn new(current: Project) -> Result<Self, ProjectError> {
        current.validate()?;
        Ok(Self {
            current: Snapshot {
                project: Arc::new(current),
                revision: Arc::new(()),
            },
            past: vec![],
            future: vec![],
        })
    }
    pub fn project(&self) -> &Project {
        self.current.project()
    }
    pub fn snapshot(&self) -> Snapshot {
        self.current.clone()
    }

    pub fn preview(&self, edit: Edit<'_>) -> Result<Preview, ProjectError> {
        self.current.preview(edit)
    }

    /// Returns false for a no-op. Failed and unchanged commands preserve redo.
    pub fn apply(&mut self, edit: Edit<'_>) -> Result<bool, ProjectError> {
        self.accept(self.preview(edit)?)
    }

    /// A session can discard stale proposals without attempting to apply them.
    pub fn is_current(&self, candidate: &Preview) -> bool {
        Arc::ptr_eq(&self.current.revision, &candidate.revision)
    }

    /// Only an explicit acceptance changes the edit. Identity is local to
    /// this session, even if undo restored byte-identical project content.
    pub fn accept(&mut self, candidate: Preview) -> Result<bool, ProjectError> {
        if !self.is_current(&candidate) {
            return Err(invalid(
                "stale preview, request a fresh cut on the current timeline",
            ));
        }
        if candidate.project == *self.project() {
            return Ok(false);
        }
        self.past
            .push(self.current.replace(Arc::new(candidate.project)));
        self.future.clear();
        Ok(true)
    }
    pub fn undo(&mut self) -> bool {
        transfer(&mut self.current, &mut self.past, &mut self.future)
    }
    pub fn redo(&mut self) -> bool {
        transfer(&mut self.current, &mut self.future, &mut self.past)
    }
}

impl Snapshot {
    fn replace(&mut self, next: Arc<Project>) -> Arc<Project> {
        self.revision = Arc::new(());
        std::mem::replace(&mut self.project, next)
    }
}

fn transfer(
    current: &mut Snapshot,
    from: &mut Vec<Arc<Project>>,
    to: &mut Vec<Arc<Project>>,
) -> bool {
    let Some(p) = from.pop() else { return false };
    to.push(current.replace(p));
    true
}

fn invalid(reason: impl Into<String>) -> ProjectError {
    ProjectError::Validation(vec![reason.into()])
}
fn locate(p: &Project, id: &str) -> Result<(usize, usize), ProjectError> {
    p.tracks
        .iter()
        .enumerate()
        .find_map(|(t, track)| track.clips.iter().position(|c| c.id == id).map(|i| (t, i)))
        .ok_or_else(|| invalid(format!("unknown clip '{id}'")))
}

impl Edit<'_> {
    fn run(self, p: &mut Project) -> Result<(), ProjectError> {
        match self {
            Self::Import(track, clip) => {
                let t = p
                    .tracks
                    .iter_mut()
                    .find(|t| t.id == track)
                    .ok_or_else(|| invalid(format!("unknown track '{track}'")))?;
                t.clips.push(clip);
                t.clips.sort_by_key(|c| c.timeline_start_ticks);
            }
            Self::Trim(id, start, end) => {
                let (t, i) = locate(p, id)?;
                let clip = &mut p.tracks[t].clips[i];
                clip.source_in_ticks = start;
                clip.source_out_ticks = end;
            }
            Self::TrimAndSnap {
                id,
                source_in,
                source_out,
                edge,
                playhead,
                tolerance,
            } => {
                let (t, i) = locate(p, id)?;
                let asset = &p.tracks[t].clips[i].asset_id;
                // Reject invalid input before computing a provisional end.
                // Both the timeline start and source duration are bounded by MAX_TICKS.
                if source_in >= source_out
                    || !p
                        .assets
                        .iter()
                        .any(|a| a.id == *asset && source_out <= a.duration_ticks)
                {
                    return Err(invalid("trim needs a nonempty range within the source"));
                }
                Self::Trim(id, source_in, source_out).run(p)?;
                Self::SnapTrim(id, edge, playhead, tolerance).run(p)?;
            }
            Self::Roll(left, right, at) => {
                let (t, i) = locate(p, left)?;
                let (other, j) = locate(p, right)?;
                if t != other || p.tracks[t].kind != TrackKind::Video {
                    return Err(invalid("roll needs one video track"));
                }
                let clips = &mut p.tracks[t].clips;
                let cut = clips[j].timeline_start_ticks;
                if clips[i].timeline_end_ticks() != Some(cut) {
                    return Err(invalid("roll needs two adjacent clips in playback order"));
                }
                if at > MAX_TICKS
                    || !p
                        .timebase
                        .is_frame_aligned(at, p.frame_rate)
                        .map_err(|e| invalid(e.to_string()))?
                {
                    return Err(invalid("roll needs a valid frame boundary"));
                }
                // The validated project bounds each operand by MAX_TICKS.
                let shift = |x: u64| {
                    (x + at)
                        .checked_sub(cut)
                        .ok_or_else(|| invalid("roll would precede the start of a source"))
                };
                clips[i].source_out_ticks = shift(clips[i].source_out_ticks)?;
                clips[j].source_in_ticks = shift(clips[j].source_in_ticks)?;
                clips[j].timeline_start_ticks = at;
            }
            Self::Split(id, at, right_id) => {
                let (t, i) = locate(p, id)?;
                let clips = &mut p.tracks[t].clips;
                let left = &mut clips[i];
                if at <= left.timeline_start_ticks || at >= left.timeline_end_ticks().unwrap() {
                    return Err(invalid(format!("split must be inside clip '{id}'")));
                }
                // The validated source range bounds this addition. A cut inside
                // a fade would truncate the envelope, so validation rejects it.
                let source = left.source_in_ticks + (at - left.timeline_start_ticks);
                let mut right = left.clone();
                right.id = right_id.into();
                right.timeline_start_ticks = at;
                right.source_in_ticks = source;
                right.audio.fade_in_ticks = 0;
                left.source_out_ticks = source;
                left.audio.fade_out_ticks = 0;
                clips.insert(i + 1, right);
                for x in &mut p.transitions {
                    if x.from_clip_id == id {
                        x.from_clip_id = right_id.into();
                    }
                }
            }
            Self::Move(id, _) | Self::Delete(id) => {
                let (t, i) = locate(p, id)?;
                let clips = &mut p.tracks[t].clips;
                if let Self::Move(_, start) = self {
                    if clips[i].timeline_start_ticks == start {
                        return Ok(());
                    }
                    clips[i].timeline_start_ticks = start;
                    clips.sort_by_key(|c| c.timeline_start_ticks);
                } else {
                    clips.remove(i);
                }
                p.transitions
                    .retain(|x| x.from_clip_id != id && x.to_clip_id != id);
            }
            Self::Snap(id, edge, head, tolerance) | Self::SnapTrim(id, edge, head, tolerance) => {
                let trim = matches!(self, Self::SnapTrim(..));
                let (t, i) = locate(p, id)?;
                let clip = &p.tracks[t].clips[i];
                let offset = match edge {
                    Edge::Start => 0,
                    Edge::End => clip.duration_ticks(),
                };
                let at = clip.timeline_start_ticks + offset;
                let step = p
                    .timebase
                    .ticks_per_frame(p.frame_rate)
                    .map_err(|e| invalid(e.to_string()))?;
                let floor = at - at % step;
                let edges = p
                    .tracks
                    .iter()
                    .flat_map(|t| &t.clips)
                    .filter(|c| c.id != id)
                    .flat_map(|c| [c.timeline_start_ticks, c.timeline_end_ticks().unwrap()]);
                // Earlier tick wins an exact tie, regardless of track order.
                let nearest = edges
                    .chain(head)
                    .chain([floor, floor + step])
                    .filter(|&x| {
                        (trim || x >= offset) && x <= MAX_TICKS && x.abs_diff(at) <= tolerance
                    })
                    .min_by_key(|&x| (x.abs_diff(at), x));
                if let Some(x) = nearest {
                    if !trim {
                        return Self::Move(id, x - offset).run(p);
                    }
                    let clip = &mut p.tracks[t].clips[i];
                    let handle = match edge {
                        Edge::Start => {
                            clip.timeline_start_ticks = x;
                            &mut clip.source_in_ticks
                        }
                        Edge::End => &mut clip.source_out_ticks,
                    };
                    // Source ticks and x are both bounded by MAX_TICKS.
                    *handle = (*handle + x)
                        .checked_sub(at)
                        .ok_or_else(|| invalid("snapped trim would precede the source"))?;
                }
            }
        }
        Ok(())
    }
}
