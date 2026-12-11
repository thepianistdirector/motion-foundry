// SPDX-License-Identifier: AGPL-3.0-only
//! Reversible edits in project ticks. History belongs to this session.
//! Every operation validates a private candidate before publishing it.
use mf_project::{Clip, Project, ProjectError, MAX_TICKS};

pub enum Edge {
    Start,
    End,
}

pub enum Edit<'a> {
    /// Track id and a fully specified clip referencing an existing asset.
    Import(&'a str, Clip),
    /// Clip id and half-open source range. Keep the timeline start fixed.
    Trim(&'a str, u64, u64),
    /// Clip id, absolute timeline tick and new right-hand id.
    Split(&'a str, u64, &'a str),
    /// Reorder on the same track by moving to an absolute start tick.
    /// Moving or deleting a clip removes transitions attached to it.
    Move(&'a str, u64),
    Delete(&'a str),
    /// Slide the whole clip to align one edge, preserving the trim.
    /// Optional playhead and inclusive tolerance are in ticks.
    Snap(&'a str, Edge, Option<u64>, u64),
}

pub struct Timeline {
    current: Project,
    past: Vec<Project>,
    future: Vec<Project>,
}

impl Timeline {
    pub fn new(current: Project) -> Result<Self, ProjectError> {
        current.validate()?;
        Ok(Self {
            current,
            past: vec![],
            future: vec![],
        })
    }
    pub fn project(&self) -> &Project {
        &self.current
    }

    /// Returns false for a no-op. Failed and unchanged commands preserve redo.
    pub fn apply(&mut self, edit: Edit<'_>) -> Result<bool, ProjectError> {
        let mut next = self.current.clone();
        edit.run(&mut next)?;
        next.validate()?;
        if next == self.current {
            return Ok(false);
        }
        self.past.push(std::mem::replace(&mut self.current, next));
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

fn transfer(current: &mut Project, from: &mut Vec<Project>, to: &mut Vec<Project>) -> bool {
    let Some(p) = from.pop() else { return false };
    to.push(std::mem::replace(current, p));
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
            Self::Snap(id, edge, head, tolerance) => {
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
                    .filter(|&x| x >= offset && x <= MAX_TICKS && x.abs_diff(at) <= tolerance)
                    .min_by_key(|&x| (x.abs_diff(at), x));
                if let Some(x) = nearest {
                    Self::Move(id, x - offset).run(p)?;
                }
            }
        }
        Ok(())
    }
}
