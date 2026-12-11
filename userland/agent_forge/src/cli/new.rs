// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! `forge new <prompt> [<folder>]`: the spec, the sealed tests and the plan
//! written from the prompt, shown once for approval, and the program built
//! into the folder. `forge run <folder>`: the same folder built again from
//! the code it holds now, after its user edited the code or the tests;
//! tests that changed since they were approved are shown and asked again.

use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

use agent_graph::hash::hex;

use super::approver::approver;
use super::args::Args;
use super::config::config;
use super::machine::keyring;
use super::pins::{keep_pins, pins};
use super::project::{read_project, seal_root_of};
use super::run::engine;
use super::watch::watched;
use crate::forge::{approved, build_folder, new_project, Built, HALL};

pub fn new(
    a: &Args,
    prompt: &str,
    folder: Option<&str>,
    answers: &mut dyn BufRead,
) -> Result<String, String> {
    let folder = folder.map_or_else(|| PathBuf::from(slug(prompt)), PathBuf::from);
    if fs::read_dir(&folder).is_ok_and(|mut entries| entries.next().is_some()) {
        return Err(format!(
            "{} is not empty: name another folder for the project",
            folder.display()
        ));
    }
    let (cfg, key) = (watched(a, config(a)?), approver(a)?);
    let lock = pins(a, &cfg.models, cfg.coder_up.as_deref())?;
    let mut engine = engine(a)?;
    keep_pins(&folder.join(HALL), &lock)?;
    let mut ask = |shown: &str| asked(shown, answers);
    let order = (prompt.trim(), folder.as_path());
    let built = new_project(&mut engine, &mut keyring(a)?, &cfg, order, key, &mut ask)?;
    told(&folder, built, &lock)
}

pub fn rebuild(a: &Args, folder: &Path, answers: &mut dyn BufRead) -> Result<String, String> {
    let (_, seals) = read_project(folder)?;
    let root = seal_root_of(&seals);
    let hexed = String::from_utf8_lossy(&hex(&root)).into_owned();
    if approved(folder) != Some(root) && a.get("approve") != Some(hexed.as_str()) {
        let mut shown: String = seals.iter().map(|(p, t)| format!("--- {p}\n{t}\n")).collect();
        shown.push_str(&format!("root    {hexed}\n"));
        if !asked(&shown, answers) {
            return told(folder, None, "");
        }
    }
    let (cfg, key) = (watched(a, config(a)?), approver(a)?);
    let lock = pins(a, &cfg.models, cfg.coder_up.as_deref())?;
    let built = build_folder(&mut engine(a)?, &mut keyring(a)?, &cfg, folder, key)?;
    told(folder, Some(built), &lock)
}

/// Shows the user what they approve and takes their answer: yes, or not.
fn asked(shown: &str, answers: &mut dyn BufRead) -> bool {
    println!("{shown}");
    println!("These tests are what the program is held to; the agents cannot change them.");
    print!("Approve them and build? Type yes to build, anything else to stop: ");
    let mut line = String::new();
    let read = io::stdout().flush().and_then(|()| answers.read_line(&mut line));
    read.is_ok() && matches!(line.trim().to_lowercase().as_str(), "y" | "yes")
}

/// What the user is told at the end; the models of a run are kept with it.
fn told(folder: &Path, built: Option<Built>, lock: &str) -> Result<String, String> {
    let at = folder.display();
    Ok(match built {
        None => format!("not approved: nothing was built. `forge run {at}` asks again\n"),
        Some(Built::Green) => {
            format!("every sealed test passes on {at} as it is: nothing to build\n")
        }
        Some(Built::Ran { outcome, run, wrote }) => {
            keep_pins(&run, lock)?;
            let files: String = wrote.iter().map(|p| format!("  {p}\n")).collect();
            let (how, see) = match outcome.shipped {
                true => {
                    (format!("shipped: {} files written in {at}\n{files}", wrote.len()), "verify")
                }
                false => (format!("not shipped: {at} is as it was\n"), "replay"),
            };
            let tasks = format!("tasks   {} of {} merged\n", outcome.merged, outcome.tasks);
            format!("{how}{tasks}run     {r}\n        forge {see} {r}\n", r = run.display())
        }
    })
}

/// A folder name from the first words of a prompt: a-z, 0-9 and `-`.
pub fn slug(prompt: &str) -> String {
    let word = |w: &str| w.chars().filter(char::is_ascii_alphanumeric).collect::<String>();
    let words: Vec<String> =
        prompt.split_whitespace().map(word).filter(|w| !w.is_empty()).take(4).collect();
    match words.is_empty() {
        true => "project".into(),
        false => words.join("-").to_lowercase(),
    }
}
