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
//! A project written from the prompt of the user: the model of the planner writes the
//! specification and its acceptance tests. A suite is taken only if it
//! parses and fails on an empty tree, run in the box: a test that passes
//! with no code asks for nothing. Refused suites go back with the reason.

use std::fs;
use std::path::Path;

use agent_graph::hash::hex;
use agent_graph::Role;

use super::config::Config;
use super::spec_judge::{judge, suite};
use super::talk::keep;
use crate::agents::{edits, spec_writer, Edit, Lang};
use crate::cli::seal_root_of;
use crate::engine::{Ask, Engine};

/// Writes the project at `project` from `prompt`, and returns the sealed
/// tests and their seal root for the user to read.
pub fn write_spec<E: Engine>(
    engines: &mut E,
    cfg: &Config,
    prompt: &str,
    project: &Path,
) -> Result<String, String> {
    let (work, lang) = (project.join(".forge"), Lang::of(prompt));
    let mut refused: Option<(String, String)> = None;
    for try_no in 0..cfg.plans {
        let again = refused.as_ref().map(|(a, w)| (a.as_str(), w.as_str()));
        let messages = spec_writer(prompt.trim(), lang, again);
        let ask = Ask {
            model: &cfg.models[Role::Planner as usize],
            messages: &messages,
            max_tokens: 2000,
            temperature_milli: if try_no == 0 { 0 } else { 500 },
            seed: cfg.seed + u64::from(try_no),
        };
        let answer = engines.ask(&ask).map_err(|e| e.to_string())?;
        keep(&work, try_no, &format!("spec-{try_no}"), &messages, &answer.text, answer.receipt)
            .map_err(|e| e.to_string())?;
        let files = edits(&answer.text);
        match judge(&files, lang, &work, &cfg.tools) {
            Ok(()) => return write(project, prompt.trim(), &files, lang),
            Err(why) => refused = Some((answer.text, why)),
        }
    }
    Err(format!("no suite was taken: {}", refused.map(|(_, w)| w).unwrap_or_default()))
}

/// The project: the user prompt with the specification after it, and the
/// suite; and what the user is to read before approving it.
fn write(project: &Path, prompt: &str, files: &[Edit], lang: Lang) -> Result<String, String> {
    let text = |f: &Edit| String::from_utf8_lossy(&f.content).into_owned();
    let spec = files.iter().find(|f| f.path == "SPEC.md").map(text).unwrap_or_default();
    fs::create_dir_all(project.join("tests/sealed")).map_err(|e| e.to_string())?;
    fs::write(project.join("PROMPT"), format!("{prompt}\n\n{spec}")).map_err(|e| e.to_string())?;
    let seals: Vec<(String, String)> =
        suite(files, lang).iter().map(|f| (f.path.clone(), text(f))).collect();
    for (path, t) in &seals {
        fs::write(project.join(path), t).map_err(|e| e.to_string())?;
    }
    let mut out: String = seals.iter().map(|(p, t)| format!("--- {p}\n{t}\n")).collect();
    out.push_str(&format!("root    {}\n", String::from_utf8_lossy(&hex(&seal_root_of(&seals)))));
    Ok(out)
}
