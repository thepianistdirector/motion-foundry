// SPDX-License-Identifier: AGPL-3.0-only
//! Read-only project checks. Machine-readable results go to stdout even on error.
use mf_cli::{inspect_cut, CutError};
use mf_project::{MediaStatus, Project, ProjectError};
use serde_json::{json, Value};
use std::{
    env,
    ffi::OsString,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

const USAGE: &str =
    "mf validate [--json] [--check-media] <project.json>\nmf inspect [--json] [--cut LEFT RIGHT] <project.json>";

fn diagnostic(code: &str, path: &str, message: &str) -> Value {
    json!({"code":code,"path":path,"message":message})
}

fn errors(error: ProjectError) -> Vec<Value> {
    match error {
        ProjectError::Io(e) => vec![diagnostic("io", "$", &e.to_string())],
        ProjectError::Json(e) => vec![diagnostic("json", "$", &e.to_string())],
        ProjectError::Validation(messages) => messages
            .into_iter()
            .map(|s| diagnostic("validation", "$", &s))
            .collect(),
    }
}

// Serde also accepts positional structs and externally tagged unit variants.
// Enforce v1 object boundaries and enum values on the original JSON.
// Opaque plugin parameters have no declared properties to recurse into.
// Typed parsing and Project::validate handle scalar and semantic rules.
fn check_shape(value: &Value, schema: &Value, path: &str) -> Result<(), Vec<Value>> {
    if let Some(choices) = schema["enum"].as_array() {
        if !choices.contains(value) {
            return Err(vec![diagnostic(
                "invalid_enum",
                path,
                &format!("Expected one of {}.", schema["enum"]),
            )]);
        }
    }
    match schema["type"].as_str() {
        Some("object") => {
            let Some(fields) = value.as_object() else {
                return Err(vec![diagnostic(
                    "expected_object",
                    path,
                    "Expected a JSON object with named fields.",
                )]);
            };
            if let Some(props) = schema["properties"].as_object() {
                for (name, child) in fields {
                    if let Some(rule) = props.get(name) {
                        check_shape(child, rule, &format!("{path}.{name}"))?;
                    }
                }
            }
        }
        Some("array") => {
            if let Some(rows) = value.as_array() {
                for (i, row) in rows.iter().enumerate() {
                    check_shape(row, &schema["items"], &format!("{path}[{i}]"))?;
                }
            }
        }
        _ => (),
    }
    Ok(())
}

fn load(path: &Path) -> Result<Project, Vec<Value>> {
    let raw = std::fs::read_to_string(path).map_err(|e| errors(e.into()))?;
    let schema: Value =
        serde_json::from_str(include_str!("../../../schemas/project.v1.schema.json"))
            .expect("checked-in v1 schema");
    let value: Value = serde_json::from_str(&raw).map_err(|e| errors(e.into()))?;
    check_shape(&value, &schema, "$")?;
    // Decode the original bytes so duplicate typed fields still fail.
    Project::from_json_str(&raw).map_err(errors)
}

// The library exposes messages without field metadata. Enrich only exact
// matches derived from known input fields. Keep one entry per original
// error, in validator order, with a root fallback if its wording changes.
fn semantic_errors(p: &Project, error: ProjectError) -> Vec<Value> {
    use std::collections::{HashMap, HashSet, VecDeque};
    let ProjectError::Validation(messages) = error else {
        return errors(error);
    };
    let assets: HashMap<_, _> = p
        .assets
        .iter()
        .filter(|a| !a.id.trim().is_empty())
        .map(|a| (a.id.as_str(), a.duration_ticks))
        .collect();
    let mut seen = HashSet::new();
    let mut fields: HashMap<String, VecDeque<_>> = HashMap::new();
    for (i, track) in p.tracks.iter().enumerate() {
        for (j, clip) in track.clips.iter().enumerate() {
            let cid = clip.id.as_str();
            let asset = clip.asset_id.as_str();
            let end = clip.source_out_ticks;
            let (code, field, message) = if cid.trim().is_empty() {
                (
                    "empty_clip_id",
                    "id",
                    format!("clip in track '{}' has an empty id", track.id),
                )
            } else if !seen.insert(cid) {
                (
                    "duplicate_clip_id",
                    "id",
                    format!("duplicate clip id '{cid}'"),
                )
            } else {
                match assets.get(asset) {
                    None => (
                        "unknown_asset",
                        "asset_id",
                        format!("clip '{cid}' references unknown asset '{asset}'"),
                    ),
                    Some(&duration) if end > duration => (
                        "source_out_of_bounds",
                        "source_out_ticks",
                        format!(
                            "clip '{cid}' source_out_ticks ({end}) exceeds asset '{asset}' duration ({duration})"
                        ),
                    ),
                    _ => continue,
                }
            };
            fields
                .entry(message)
                .or_default()
                .push_back((code, format!("$.tracks[{i}].clips[{j}].{field}")));
        }
    }
    messages
        .into_iter()
        .map(
            |message| match fields.get_mut(&message).and_then(VecDeque::pop_front) {
                Some((code, path)) => diagnostic(code, &path, &message),
                None => diagnostic("validation", "$", &message),
            },
        )
        .collect()
}

fn check(path: &Path, inspect: bool, media: bool) -> Result<Value, Vec<Value>> {
    let p = load(path)?;
    let mut diagnostics = p
        .validate()
        .err()
        .map(|e| semantic_errors(&p, e))
        .unwrap_or_default();
    if media {
        for asset in p.check_media(path.parent().unwrap_or(Path::new("."))) {
            let (code, hint) = match asset.status {
                MediaStatus::Available => continue,
                MediaStatus::Missing => (
                    "missing_media",
                    "Restore the original file at this path and retry.",
                ),
                MediaStatus::NotAFile => ("not_a_file", "Expected a regular media file."),
                MediaStatus::Inaccessible => (
                    "inaccessible_media",
                    "Check access to the source file and its parent directory.",
                ),
            };
            diagnostics.push(diagnostic(
                code,
                &asset.declared_path,
                &format!("Asset '{}'. {hint}", asset.asset_id),
            ));
        }
    }
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    if inspect {
        Ok(json!({
            "schema_version":p.schema_version,
            "timebase":p.timebase,
            "frame_rate":p.frame_rate,
            "duration_ticks":p.total_duration_ticks(),
            "tracks":p.tracks.len(),
            "clips":p.tracks.iter().map(|t|t.clips.len()).sum::<usize>(),
            "assets":p.assets.len()
        }))
    } else {
        Ok(json!({"valid":true,"diagnostics":[]}))
    }
}

fn execute(args: &[OsString], machine: &mut bool) -> Result<Value, Vec<Value>> {
    let usage = || vec![diagnostic("usage", "$", USAGE)];
    let Some((command, options)) = args.split_first() else {
        return Err(usage());
    };
    let inspect = command == "inspect";
    let mut bad = !inspect && command != "validate";
    let mut media = false;
    let mut path = None;
    let mut flags = true;
    let mut cut = None;
    let mut iter = options.iter();
    while let Some(arg) = iter.next() {
        match arg.to_str().filter(|_| flags) {
            Some("--cut") if inspect && cut.is_none() => {
                let mut id = || iter.next().and_then(|s| s.to_str()).ok_or_else(usage);
                cut = Some((id()?, id()?));
            }
            Some("--") => flags = false,
            Some("--json") => *machine = true,
            Some("--check-media") if !inspect => media = true,
            Some(s) if s.starts_with('-') => bad = true,
            _ if path.is_none() => path = Some(Path::new(arg)),
            _ => bad = true,
        }
    }
    if bad {
        return Err(usage());
    }
    let path = path.ok_or_else(usage)?;
    if let Some((left, right)) = cut {
        // A failed selection must not echo private project fields either.
        return load(path)
            .map_err(|_| CutError::InvalidProject)
            .and_then(|project| inspect_cut(&project, left, right))
            .map_err(|error| {
                vec![match error {
                    CutError::InvalidProject => diagnostic(
                        "invalid_project",
                        "$",
                        "Run mf validate locally before sharing this cut.",
                    ),
                    CutError::NotAdjacent => diagnostic(
                        "invalid_cut",
                        "$",
                        "Choose adjacent clips on one video track in playback order.",
                    ),
                }]
            });
    }
    check(path, inspect, media)
}

fn run(mut out: impl Write) -> io::Result<ExitCode> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        writeln!(out, "{USAGE}")?;
        return Ok(ExitCode::SUCCESS);
    }
    let mut machine = false;
    let result = execute(&args, &mut machine);
    let success = result.is_ok();
    match result {
        Ok(value) if machine => writeln!(out, "{value}")?,
        Ok(value) if value["format"] == "mf.cut.v1" => {
            let cut = value["cut_ticks"].as_u64().unwrap();
            let step = value["ticks_per_frame"].as_u64().unwrap();
            writeln!(out, "# Cut review · mf.cut.v1\n")?;
            if cut.is_multiple_of(step) {
                writeln!(out, "Frame {} · {cut} ticks", cut / step)?;
            } else {
                writeln!(
                    out,
                    "Between frames {} and {} · {cut} ticks",
                    cut / step,
                    cut / step + 1
                )?;
            }
            writeln!(out,"\n{}/{} fps · {} ticks per second · {step} ticks per frame · {} transition ticks\n",
                value["frame_rate"]["num"],value["frame_rate"]["den"],value["ticks_per_second"],value["transition_ticks"])?;
            writeln!(
                out,
                "| Shot | Timeline start | Source in | Source out (exclusive) | Source length |"
            )?;
            writeln!(out, "| --- | ---: | ---: | ---: | ---: |")?;
            for (label, shot) in [
                ("Outgoing", &value["outgoing"]),
                ("Incoming", &value["incoming"]),
            ] {
                writeln!(
                    out,
                    "| {label} | {} | {} | {} | {} |",
                    shot["start_ticks"],
                    shot["source_in_ticks"],
                    shot["source_out_ticks"],
                    shot["source_duration_ticks"]
                )?;
            }
        }
        Ok(value) if value["valid"] == true => writeln!(out, "valid")?,
        Ok(value) => {
            for (key, v) in value.as_object().unwrap() {
                writeln!(out, "{key}: {v}")?;
            }
        }
        Err(ds) if machine => writeln!(out, "{}", json!({"valid":false,"diagnostics":ds}))?,
        Err(ds) => {
            for d in ds {
                // Preserve one line per diagnostic even for paths containing newlines.
                writeln!(
                    out,
                    "{} {} {}",
                    d["code"].as_str().unwrap(),
                    d["path"],
                    d["message"]
                )?;
            }
        }
    }
    Ok(if success {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn main() -> ExitCode {
    run(io::stdout().lock()).unwrap_or(ExitCode::FAILURE)
}
