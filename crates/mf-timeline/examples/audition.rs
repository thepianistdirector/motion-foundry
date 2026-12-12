// SPDX-License-Identifier: AGPL-3.0-only
//! Read one command per line. Only "show" emits project JSON and exits.
//! Example: audition story.json clip-1 clip-2
//! offer 899 / offer 901 / roll 902 / keep 1 (stale) / undo / show
use mf_project::Project;
use mf_timeline::{Edit::Roll, Timeline};
use std::{env, error::Error, io};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [file, left, right] = args.as_slice() else {
        return Err("usage: audition PROJECT LEFT_CLIP RIGHT_CLIP".into());
    };
    let mut timeline = Timeline::new(Project::load_from_path(file)?)?;
    let mut offers = Vec::new();
    eprintln!("Enter offer FRAME, roll FRAME, keep NUMBER, undo, redo or show.");
    for line in io::stdin().lines() {
        let line = line?;
        let words: Vec<_> = line.split_whitespace().collect();
        match words.as_slice() {
            [cmd @ ("offer" | "roll"), frame] => {
                let p = timeline.project();
                let Some(at) = frame
                    .parse()
                    .ok()
                    .and_then(|n| p.timebase.frames_to_ticks(n, p.frame_rate).ok())
                else {
                    eprintln!("Invalid frame.");
                    continue;
                };
                let edit = Roll(left, right, at);
                if *cmd == "offer" {
                    if offers.len() >= 32 {
                        eprintln!("Offer limit reached.");
                        continue;
                    }
                    let candidate = match timeline.preview(edit) {
                        Ok(c) => c,
                        Err(e) => {
                            eprintln!("{e}");
                            continue;
                        }
                    };
                    let old = p
                        .tracks
                        .iter()
                        .flat_map(|t| &t.clips)
                        .find(|c| c.id == *right)
                        .unwrap();
                    offers.push(Some(candidate));
                    eprintln!(
                        "Offer {} · {left} → {right} · {} → {at} ticks",
                        offers.len(),
                        old.timeline_start_ticks
                    );
                } else {
                    if let Err(e) = timeline.apply(edit) {
                        eprintln!("{e}");
                        continue;
                    }
                    eprintln!("Manual cut at frame {frame}.");
                }
            }
            ["keep", n] => {
                let choice = n
                    .parse::<usize>()
                    .ok()
                    .and_then(|id| id.checked_sub(1))
                    .and_then(|i| offers.get_mut(i))
                    .and_then(Option::take);
                if let Some(candidate) = choice {
                    match timeline.accept(candidate) {
                        Err(e) => eprintln!("{e}"),
                        Ok(_) => eprintln!("Kept offer {n}."),
                    }
                } else {
                    eprintln!("No such pending offer.")
                }
            }
            ["undo"] => {
                if !timeline.undo() {
                    eprintln!("Nothing to undo.");
                }
            }
            ["redo"] => {
                if !timeline.redo() {
                    eprintln!("Nothing to redo.");
                }
            }
            ["show"] => {
                print!("{}", timeline.project().to_json_string_pretty()?);
                break;
            }
            _ => eprintln!("Unknown command. Use show to print the current edit."),
        }
    }
    Ok(())
}
