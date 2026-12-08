// SPDX-License-Identifier: AGPL-3.0-only
//! Portable project contract for Motion Foundry.
//!
//! A project is one inspectable UTF-8 JSON file (`schema_version = 1`, see
//! `schemas/project.v1.schema.json` and ADR-0001). Every timeline position,
//! trim, transition and fade is an integer number of ticks against the
//! project [`Timebase`]. This crate parses, validates, diagnoses missing
//! media and saves projects atomically; it never touches source media.

pub mod time;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use time::{FrameRate, TimeError, Timebase, DEFAULT_TICKS_PER_SECOND};

/// The only schema version this crate reads and writes.
pub const CURRENT_SCHEMA_VERSION: u32 = 1;

/// Largest tick value a project may hold: 2^53 - 1, so every tick survives a
/// round trip through JavaScript numbers in the desktop WebView and through
/// any JSON parser that uses IEEE-754 doubles. At 60,000 ticks per second
/// this is about 4,700 years.
pub const MAX_TICKS: u64 = (1 << 53) - 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub timebase: Timebase,
    pub frame_rate: FrameRate,
    pub resolution: Resolution,
    pub assets: Vec<Asset>,
    pub tracks: Vec<Track>,
    #[serde(default)]
    pub titles: Vec<TitleOverlay>,
    #[serde(default)]
    pub transitions: Vec<Transition>,
    #[serde(default)]
    pub audio_master: AudioMaster,
    pub export_profile: ExportProfile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resolution {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Video,
    Audio,
    Image,
}

/// A source media file the edit refers to. The project stores a path, never
/// the media itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub id: String,
    pub kind: MediaKind,
    /// Path to the source file, relative to the project file's directory
    /// (recommended, keeps the project portable) or absolute.
    pub path: String,
    /// Usable length of the source in project ticks.
    pub duration_ticks: u64,
    /// Optional lowercase hex SHA-256 of the source file. `null` reads as
    /// absent and is omitted on save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// Optional SPDX license identifier of the source media.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackKind {
    Video,
    Audio,
}

impl TrackKind {
    /// Video tracks hold video and still images; audio tracks hold audio
    /// files and the audio of video files.
    pub fn accepts(self, media: MediaKind) -> bool {
        matches!(
            (self, media),
            (TrackKind::Video, MediaKind::Video | MediaKind::Image)
                | (TrackKind::Audio, MediaKind::Audio | MediaKind::Video)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
    pub id: String,
    pub kind: TrackKind,
    #[serde(default)]
    pub muted: bool,
    pub clips: Vec<Clip>,
}

/// A trimmed range of one asset placed on a track.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clip {
    pub id: String,
    pub asset_id: String,
    /// Where the clip starts on the project timeline.
    pub timeline_start_ticks: u64,
    /// Trim in-point inside the source.
    pub source_in_ticks: u64,
    /// Trim out-point inside the source; strictly after `source_in_ticks`.
    pub source_out_ticks: u64,
    #[serde(default)]
    pub audio: ClipAudio,
}

impl Clip {
    pub fn duration_ticks(&self) -> u64 {
        self.source_out_ticks.saturating_sub(self.source_in_ticks)
    }

    /// End of the clip on the timeline (exclusive), or `None` on overflow.
    pub fn timeline_end_ticks(&self) -> Option<u64> {
        self.timeline_start_ticks.checked_add(self.duration_ticks())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClipAudio {
    /// Linear gain, 1.0 = unchanged.
    #[serde(default = "unity_gain")]
    pub volume: f64,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub fade_in_ticks: u64,
    #[serde(default)]
    pub fade_out_ticks: u64,
}

impl Default for ClipAudio {
    fn default() -> Self {
        Self {
            volume: 1.0,
            muted: false,
            fade_in_ticks: 0,
            fade_out_ticks: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AudioMaster {
    /// Linear gain, 1.0 = unchanged.
    #[serde(default = "unity_gain")]
    pub volume: f64,
    #[serde(default)]
    pub muted: bool,
}

impl Default for AudioMaster {
    fn default() -> Self {
        Self {
            volume: 1.0,
            muted: false,
        }
    }
}

fn unity_gain() -> f64 {
    1.0
}

/// A title rendered by a (sandboxed) plugin over the timeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TitleOverlay {
    pub id: String,
    pub plugin_id: String,
    pub text: String,
    pub start_ticks: u64,
    pub duration_ticks: u64,
    /// Plugin parameters, passed through unchanged.
    #[serde(default)]
    pub params: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitionKind {
    Crossfade,
}

/// A transition across the cut between two adjacent clips on one video track.
///
/// The transition is centred on the cut: with `d = duration_ticks`, it starts
/// `d / 2` ticks (rounded down) before the cut and ends `d - d / 2` ticks
/// after it. The outgoing clip keeps playing past its out-point for the part
/// after the cut, so its source needs that much tail handle; the incoming
/// clip starts before its in-point for the part before the cut, so its
/// source needs that much head handle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    pub id: String,
    pub kind: TransitionKind,
    pub from_clip_id: String,
    pub to_clip_id: String,
    pub duration_ticks: u64,
}

impl Transition {
    /// Ticks of the transition before the cut.
    pub fn ticks_before_cut(&self) -> u64 {
        self.duration_ticks / 2
    }

    /// Ticks of the transition after the cut.
    pub fn ticks_after_cut(&self) -> u64 {
        self.duration_ticks - self.duration_ticks / 2
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportProfile {
    pub container: String,
    pub video_codec: String,
    pub pixel_format: String,
    pub audio_codec: String,
    pub audio_sample_rate_hz: u32,
}

impl Default for ExportProfile {
    /// The v0.1 approved profile: H.264 yuv420p + AAC 48 kHz in MP4.
    fn default() -> Self {
        Self {
            container: "mp4".to_string(),
            video_codec: "libx264".to_string(),
            pixel_format: "yuv420p".to_string(),
            audio_codec: "aac".to_string(),
            audio_sample_rate_hz: 48_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaStatus {
    /// A regular file exists at the resolved path.
    Available,
    /// Nothing exists at the resolved path.
    Missing,
    /// Something other than a regular file (e.g. a directory) is there.
    NotAFile,
    /// The path could not be checked (e.g. permission denied); the file may exist.
    Inaccessible,
}

/// The state of one asset's source file on disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaDiagnostic {
    pub asset_id: String,
    pub declared_path: String,
    pub resolved_path: PathBuf,
    pub status: MediaStatus,
}

#[derive(Debug, Error)]
pub enum ProjectError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("validation failed with {} error(s): {}", .0.len(), .0.join("; "))]
    Validation(Vec<String>),
}

impl Project {
    /// Parses a project from JSON. Parsing checks shape only; call
    /// [`Project::validate`] for the semantic rules.
    pub fn from_json_str(raw: &str) -> Result<Self, ProjectError> {
        Ok(serde_json::from_str(raw)?)
    }

    /// Canonical serialization: pretty-printed JSON, fields in declaration
    /// order, trailing newline. Byte-stable, so projects diff cleanly in git.
    pub fn to_json_string_pretty(&self) -> Result<String, ProjectError> {
        let mut s = serde_json::to_string_pretty(self)?;
        s.push('\n');
        Ok(s)
    }

    /// Reads and parses a project file. Missing source media never fails
    /// loading; use [`Project::check_media`] to diagnose it.
    pub fn load_from_path(path: impl AsRef<Path>) -> Result<Self, ProjectError> {
        let raw = fs::read_to_string(path)?;
        Self::from_json_str(&raw)
    }

    /// Validates, then atomically replaces `path` with the canonical JSON:
    /// write a new temporary sibling, flush it to disk, rename it over the
    /// destination. A failure before the rename leaves the existing file
    /// untouched; if only the final directory sync fails, the error is
    /// returned but the new content may already be in place.
    pub fn save_atomic(&self, path: impl AsRef<Path>) -> Result<(), ProjectError> {
        self.validate()?;
        let path = path.as_ref();
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let serialized = self.to_json_string_pretty()?;
        // The bytes we are about to commit must read back as this project.
        if Self::from_json_str(&serialized)? != *self {
            return Err(ProjectError::Validation(vec![
                "serialized project does not read back identically".to_string(),
            ]));
        }

        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("project.json");
        // pid + per-process counter + clock: unique within and across processes.
        static SAVES: AtomicU64 = AtomicU64::new(0);
        let seq = SAVES.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let tmp_path = parent.join(format!(
            ".{file_name}.{}.{seq}.{nanos}.tmp",
            std::process::id()
        ));

        replace_atomically(&tmp_path, path, parent, serialized.as_bytes())?;
        Ok(())
    }

    /// Checks every rule a v1 project must satisfy and reports all
    /// violations at once.
    pub fn validate(&self) -> Result<(), ProjectError> {
        let mut errors = Vec::new();
        self.validate_header(&mut errors);
        let assets = self.validate_assets(&mut errors);
        let clips = self.validate_tracks(&assets, &mut errors);
        self.validate_titles(&mut errors);
        self.validate_transitions(&clips, &mut errors);
        if errors.is_empty() {
            Ok(())
        } else {
            Err(ProjectError::Validation(errors))
        }
    }

    fn validate_header(&self, errors: &mut Vec<String>) {
        if self.schema_version != CURRENT_SCHEMA_VERSION {
            errors.push(format!(
                "unsupported schema_version {} (expected {CURRENT_SCHEMA_VERSION})",
                self.schema_version
            ));
        }
        if self.id.trim().is_empty() {
            errors.push("project id must not be empty".to_string());
        }
        if self.name.trim().is_empty() {
            errors.push("project name must not be empty".to_string());
        }
        if self.resolution.width == 0 || self.resolution.height == 0 {
            errors.push("resolution width and height must be positive".to_string());
        }
        if let Err(err) = self.timebase.ticks_per_frame(self.frame_rate) {
            errors.push(err.to_string());
        }
        check_gain("audio_master.volume", self.audio_master.volume, errors);
        let ep = &self.export_profile;
        for (field, value) in [
            ("container", &ep.container),
            ("video_codec", &ep.video_codec),
            ("pixel_format", &ep.pixel_format),
            ("audio_codec", &ep.audio_codec),
        ] {
            if value.trim().is_empty() {
                errors.push(format!("export_profile.{field} must not be empty"));
            }
        }
        if ep.audio_sample_rate_hz == 0 {
            errors.push("export_profile.audio_sample_rate_hz must be > 0".to_string());
        }
    }

    fn validate_assets(&self, errors: &mut Vec<String>) -> HashMap<&str, &Asset> {
        let mut by_id = HashMap::new();
        for asset in &self.assets {
            if asset.id.trim().is_empty() {
                errors.push("asset id must not be empty".to_string());
                continue;
            }
            if by_id.insert(asset.id.as_str(), asset).is_some() {
                errors.push(format!("duplicate asset id '{}'", asset.id));
            }
            if asset.path.trim().is_empty() {
                errors.push(format!("asset '{}' path must not be empty", asset.id));
            }
            if asset.duration_ticks == 0 {
                errors.push(format!("asset '{}' duration_ticks must be > 0", asset.id));
            }
            check_ticks(
                &format!("asset '{}' duration_ticks", asset.id),
                asset.duration_ticks,
                errors,
            );
            if asset
                .license
                .as_deref()
                .is_some_and(|l| l.trim().is_empty())
            {
                errors.push(format!("asset '{}' license must not be empty", asset.id));
            }
            if let Some(digest) = &asset.sha256 {
                let ok = digest.len() == 64
                    && digest
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
                if !ok {
                    errors.push(format!(
                        "asset '{}' sha256 must be 64 lowercase hex characters",
                        asset.id
                    ));
                }
            }
        }
        by_id
    }

    fn validate_tracks<'a>(
        &'a self,
        assets: &HashMap<&str, &'a Asset>,
        errors: &mut Vec<String>,
    ) -> HashMap<&'a str, PlacedClip<'a>> {
        let mut track_ids = HashSet::new();
        let mut clips: HashMap<&str, PlacedClip<'a>> = HashMap::new();
        let mut clip_ids = HashSet::new();

        for track in &self.tracks {
            if track.id.trim().is_empty() {
                errors.push("track id must not be empty".to_string());
            } else if !track_ids.insert(track.id.as_str()) {
                errors.push(format!("duplicate track id '{}'", track.id));
            }

            let mut spans: Vec<(u64, u64, &str)> = Vec::new();
            for clip in &track.clips {
                let cid = clip.id.as_str();
                if cid.trim().is_empty() {
                    errors.push(format!("clip in track '{}' has an empty id", track.id));
                    continue;
                }
                if !clip_ids.insert(cid) {
                    errors.push(format!("duplicate clip id '{cid}'"));
                    continue;
                }
                for (field, value) in [
                    ("timeline_start_ticks", clip.timeline_start_ticks),
                    ("source_in_ticks", clip.source_in_ticks),
                    ("source_out_ticks", clip.source_out_ticks),
                ] {
                    check_ticks(&format!("clip '{cid}' {field}"), value, errors);
                }
                if clip.source_out_ticks <= clip.source_in_ticks {
                    errors.push(format!(
                        "clip '{cid}' must have source_out_ticks > source_in_ticks"
                    ));
                }
                let duration = clip.duration_ticks();
                match clip.timeline_end_ticks() {
                    Some(end) if end <= MAX_TICKS => {
                        if duration > 0 {
                            spans.push((clip.timeline_start_ticks, end, cid));
                        }
                    }
                    _ => errors.push(format!("clip '{cid}' ends past the maximum tick")),
                }
                check_gain(
                    &format!("clip '{cid}' audio.volume"),
                    clip.audio.volume,
                    errors,
                );
                let fades = clip
                    .audio
                    .fade_in_ticks
                    .checked_add(clip.audio.fade_out_ticks);
                if !matches!(fades, Some(f) if f <= duration) {
                    errors.push(format!(
                        "clip '{cid}' audio fades together exceed the clip duration ({duration} ticks)"
                    ));
                }

                match assets.get(clip.asset_id.as_str()) {
                    None => errors.push(format!(
                        "clip '{cid}' references unknown asset '{}'",
                        clip.asset_id
                    )),
                    Some(asset) => {
                        if !track.kind.accepts(asset.kind) {
                            errors.push(format!(
                                "clip '{cid}' puts {:?} asset '{}' on {:?} track '{}'",
                                asset.kind, asset.id, track.kind, track.id
                            ));
                        }
                        if clip.source_out_ticks > asset.duration_ticks {
                            errors.push(format!(
                                "clip '{cid}' source_out_ticks ({}) exceeds asset '{}' duration ({})",
                                clip.source_out_ticks, asset.id, asset.duration_ticks
                            ));
                        }
                        clips.insert(cid, PlacedClip { track, clip, asset });
                    }
                }
            }

            spans.sort_unstable();
            for pair in spans.windows(2) {
                let (_, prev_end, prev_id) = pair[0];
                let (next_start, _, next_id) = pair[1];
                if next_start < prev_end {
                    errors.push(format!(
                        "clips '{prev_id}' and '{next_id}' overlap on track '{}'",
                        track.id
                    ));
                }
            }
        }
        clips
    }

    fn validate_titles(&self, errors: &mut Vec<String>) {
        let mut ids = HashSet::new();
        for title in &self.titles {
            if title.id.trim().is_empty() {
                errors.push("title id must not be empty".to_string());
            } else if !ids.insert(title.id.as_str()) {
                errors.push(format!("duplicate title id '{}'", title.id));
            }
            if title.plugin_id.trim().is_empty() {
                errors.push(format!("title '{}' plugin_id must not be empty", title.id));
            }
            if title.duration_ticks == 0 {
                errors.push(format!("title '{}' duration_ticks must be > 0", title.id));
            }
            match title.start_ticks.checked_add(title.duration_ticks) {
                Some(end) if end <= MAX_TICKS => {}
                _ => errors.push(format!("title '{}' ends past the maximum tick", title.id)),
            }
        }
    }

    fn validate_transitions(
        &self,
        clips: &HashMap<&str, PlacedClip<'_>>,
        errors: &mut Vec<String>,
    ) {
        let mut ids = HashSet::new();
        let mut outgoing = HashSet::new();
        let mut incoming = HashSet::new();
        // Ticks of each clip used by the transition out of it (before its
        // cut) and by the transition into it (after its cut).
        let mut used_at_tail: HashMap<&str, u64> = HashMap::new();
        let mut used_at_head: HashMap<&str, u64> = HashMap::new();
        for tr in &self.transitions {
            let tid = tr.id.as_str();
            if tid.trim().is_empty() {
                errors.push("transition id must not be empty".to_string());
            } else if !ids.insert(tid) {
                errors.push(format!("duplicate transition id '{tid}'"));
            }
            if tr.duration_ticks == 0 {
                errors.push(format!("transition '{tid}' duration_ticks must be > 0"));
                continue;
            }
            check_ticks(
                &format!("transition '{tid}' duration_ticks"),
                tr.duration_ticks,
                errors,
            );
            if tr.from_clip_id == tr.to_clip_id {
                errors.push(format!(
                    "transition '{tid}' cannot connect clip '{}' to itself",
                    tr.from_clip_id
                ));
                continue;
            }
            if !outgoing.insert(tr.from_clip_id.as_str()) {
                errors.push(format!(
                    "clip '{}' is the outgoing side of more than one transition",
                    tr.from_clip_id
                ));
            }
            if !incoming.insert(tr.to_clip_id.as_str()) {
                errors.push(format!(
                    "clip '{}' is the incoming side of more than one transition",
                    tr.to_clip_id
                ));
            }
            let (from, to) = match (
                clips.get(tr.from_clip_id.as_str()),
                clips.get(tr.to_clip_id.as_str()),
            ) {
                (Some(from), Some(to)) => (from, to),
                (from, to) => {
                    if from.is_none() {
                        errors.push(format!(
                            "transition '{tid}' references unknown from_clip_id '{}'",
                            tr.from_clip_id
                        ));
                    }
                    if to.is_none() {
                        errors.push(format!(
                            "transition '{tid}' references unknown to_clip_id '{}'",
                            tr.to_clip_id
                        ));
                    }
                    continue;
                }
            };
            if from.track.id != to.track.id || from.track.kind != TrackKind::Video {
                errors.push(format!(
                    "transition '{tid}' must join two clips on the same video track"
                ));
                continue;
            }
            if from.clip.timeline_end_ticks() != Some(to.clip.timeline_start_ticks) {
                errors.push(format!(
                    "transition '{tid}' needs clip '{}' to end exactly where clip '{}' starts",
                    from.clip.id, to.clip.id
                ));
                continue;
            }
            let before = tr.ticks_before_cut();
            let after = tr.ticks_after_cut();
            let tail_handle = from
                .asset
                .duration_ticks
                .saturating_sub(from.clip.source_out_ticks);
            let head_handle = to.clip.source_in_ticks;
            if after > tail_handle {
                errors.push(format!(
                    "transition '{tid}' needs {after} ticks of tail handle after clip '{}' but its source has {tail_handle}",
                    from.clip.id
                ));
            }
            if before > head_handle {
                errors.push(format!(
                    "transition '{tid}' needs {before} ticks of head handle before clip '{}' but its source has {head_handle}",
                    to.clip.id
                ));
            }
            if before > from.clip.duration_ticks() || after > to.clip.duration_ticks() {
                errors.push(format!(
                    "transition '{tid}' is longer than the clips it joins"
                ));
            }
            used_at_tail.insert(from.clip.id.as_str(), before);
            used_at_head.insert(to.clip.id.as_str(), after);
        }
        let mut shared: Vec<_> = used_at_head
            .iter()
            .filter_map(|(id, head)| used_at_tail.get(id).map(|tail| (*id, *head, *tail)))
            .collect();
        shared.sort_unstable();
        for (id, head, tail) in shared {
            let duration = clips[id].clip.duration_ticks();
            if !matches!(head.checked_add(tail), Some(used) if used <= duration) {
                errors.push(format!(
                    "clip '{id}' is too short for its two transitions ({head} + {tail} ticks > {duration})"
                ));
            }
        }
    }

    /// Project length in ticks: the latest end of any clip or title.
    pub fn total_duration_ticks(&self) -> u64 {
        let clip_end = self
            .tracks
            .iter()
            .flat_map(|t| t.clips.iter())
            .filter_map(Clip::timeline_end_ticks)
            .max()
            .unwrap_or(0);
        let title_end = self
            .titles
            .iter()
            .filter_map(|t| t.start_ticks.checked_add(t.duration_ticks))
            .max()
            .unwrap_or(0);
        clip_end.max(title_end)
    }

    /// Reports, per asset, whether its source file exists. Relative paths
    /// resolve against `base_dir` (the project file's directory). Read-only:
    /// the project is never modified.
    pub fn check_media(&self, base_dir: impl AsRef<Path>) -> Vec<MediaDiagnostic> {
        let base_dir = base_dir.as_ref();
        self.assets
            .iter()
            .map(|asset| {
                let declared = Path::new(&asset.path);
                let resolved = if declared.is_absolute() {
                    declared.to_path_buf()
                } else {
                    base_dir.join(declared)
                };
                let status = match fs::metadata(&resolved) {
                    Ok(meta) if meta.is_file() => MediaStatus::Available,
                    Ok(_) => MediaStatus::NotAFile,
                    Err(e)
                        if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) =>
                    {
                        MediaStatus::Missing
                    }
                    Err(_) => MediaStatus::Inaccessible,
                };
                MediaDiagnostic {
                    asset_id: asset.id.clone(),
                    declared_path: asset.path.clone(),
                    resolved_path: resolved,
                    status,
                }
            })
            .collect()
    }
}

/// Writes `bytes` to the new file `tmp`, then renames it over `dest`,
/// keeping `dest`'s permissions when it already exists. `tmp` is removed on
/// failure only if this call created it, so a name clash never deletes
/// another writer's file.
fn replace_atomically(tmp: &Path, dest: &Path, dir: &Path, bytes: &[u8]) -> std::io::Result<()> {
    // Only a destination that does not exist counts as new; any other
    // lookup failure (e.g. permission denied) stops the save untouched.
    let existing = match fs::metadata(dest) {
        Ok(meta) => Some(meta.permissions()),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    // Never expose a restricted project through a wider temp file.
    #[cfg(unix)]
    if existing.is_some() {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options.open(tmp)?;
    let result = write_then_rename(file, tmp, dest, dir, bytes, existing);
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

fn write_then_rename(
    mut file: fs::File,
    tmp: &Path,
    dest: &Path,
    dir: &Path,
    bytes: &[u8],
    permissions: Option<fs::Permissions>,
) -> std::io::Result<()> {
    file.write_all(bytes)?;
    if let Some(permissions) = permissions {
        file.set_permissions(permissions)?;
    }
    file.sync_all()?;
    drop(file);
    fs::rename(tmp, dest)?;
    // Persist the rename itself. Directories cannot be opened this way on
    // Windows, where the rename is already durable.
    #[cfg(unix)]
    fs::File::open(dir)?.sync_all()?;
    #[cfg(not(unix))]
    let _ = dir;
    Ok(())
}

struct PlacedClip<'a> {
    track: &'a Track,
    clip: &'a Clip,
    asset: &'a Asset,
}

fn check_ticks(what: &str, value: u64, errors: &mut Vec<String>) {
    if value > MAX_TICKS {
        errors.push(format!(
            "{what} ({value}) exceeds the maximum tick {MAX_TICKS}"
        ));
    }
}

fn check_gain(what: &str, value: f64, errors: &mut Vec<String>) {
    if !value.is_finite() || value < 0.0 {
        errors.push(format!("{what} must be finite and >= 0.0"));
    }
}

#[cfg(test)]
mod tests;
