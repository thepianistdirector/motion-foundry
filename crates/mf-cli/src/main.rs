// SPDX-License-Identifier: AGPL-3.0-only
//! Read-only project checks. Machine-readable results go to stdout even on error.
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
    "mf validate [--json] [--check-media] <project.json>\nmf inspect [--json] <project.json>";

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

fn check(path: &Path, inspect: bool, media: bool) -> Result<Value, Vec<Value>> {
    let p = Project::load_from_path(path).map_err(errors)?;
    let mut diagnostics = p.validate().err().map(errors).unwrap_or_default();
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

fn execute(args: &[OsString]) -> Result<Value, Vec<Value>> {
    let usage = || vec![diagnostic("usage", "$", USAGE)];
    let inspect = match args.first().and_then(|s| s.to_str()) {
        Some("inspect") => true,
        Some("validate") => false,
        _ => return Err(usage()),
    };
    let mut media = false;
    let mut path = None;
    let mut flags = true;
    for arg in &args[1..] {
        match arg.to_str().filter(|_| flags) {
            Some("--") => flags = false,
            Some("--json") => (),
            Some("--check-media") if !inspect => media = true,
            Some(s) if s.starts_with('-') => return Err(usage()),
            _ if path.is_none() => path = Some(Path::new(arg)),
            _ => return Err(usage()),
        }
    }
    check(path.ok_or_else(usage)?, inspect, media)
}

fn run(mut out: impl Write) -> io::Result<ExitCode> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        writeln!(out, "{USAGE}")?;
        return Ok(ExitCode::SUCCESS);
    }
    let machine = args
        .iter()
        .take_while(|a| *a != "--")
        .any(|a| a == "--json");
    let result = execute(&args);
    let success = result.is_ok();
    match result {
        Ok(value) if machine => writeln!(out, "{value}")?,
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
