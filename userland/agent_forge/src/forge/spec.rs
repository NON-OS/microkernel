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
//! A project written from the prompt of the owner: the model of the planner writes the
//! specification and its acceptance tests. A suite is taken only if it
//! parses and fails on an empty tree, run in the box: a test that passes
//! with no code asks for nothing. Refused suites go back with the reason.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use agent_graph::hash::hex;
use agent_graph::Role;

use super::config::Config;
use super::talk::keep;
use crate::agents::{edits, spec_writer, Edit};
use crate::check::run_tests;
use crate::cli::seal_root_of;
use crate::engine::{Ask, Engine};
use crate::jail::{run, Boxed};
use crate::tree::{clear, Tree};

/// Writes the project at `project` from `prompt`, and returns the sealed
/// tests and their seal root for the owner to read.
pub fn write_spec<E: Engine>(
    engines: &mut E,
    cfg: &Config,
    prompt: &str,
    project: &Path,
) -> Result<String, String> {
    let work = project.join(".forge");
    let mut refused: Option<(String, String)> = None;
    for try_no in 0..cfg.plans {
        let messages =
            spec_writer(prompt.trim(), refused.as_ref().map(|(a, w)| (a.as_str(), w.as_str())));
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
        match judge(&files, &work, &cfg.tools) {
            Ok(()) => return write(project, prompt.trim(), &files),
            Err(why) => refused = Some((answer.text, why)),
        }
    }
    Err(format!("no suite was taken: {}", refused.map(|(_, w)| w).unwrap_or_default()))
}

/// Why the files are not a suite to seal, if they are not.
fn judge(files: &[Edit], work: &Path, tools: &[PathBuf]) -> Result<(), String> {
    if !files.iter().any(|f| f.path == "SPEC.md" && !f.content.trim_ascii().is_empty()) {
        return Err("there is no SPEC.md".into());
    }
    let tests = suite(files);
    if tests.is_empty() {
        return Err("there is no tests/sealed/test_<name>.py".into());
    }
    let mut tree = Tree::default();
    tests.iter().for_each(|t| {
        tree.files.insert(t.path.clone(), t.content.clone());
    });
    let (wt, stage) = (work.join("check/tree"), work.join("check/box"));
    // A check from an earlier try is replaced whole.
    clear(&work.join("check")).map_err(|e| e.to_string())?;
    tree.write(&wt).map_err(|e| e.to_string())?;
    fs::create_dir_all(&stage).map_err(|e| e.to_string())?;
    let b = Boxed { stage: &stage, worktree: &wt, writes: &[], added: None, tools };
    for t in &tests {
        let parse =
            ["python3", "-c", "import ast,sys; ast.parse(open(sys.argv[1]).read())", &t.path];
        let ran = run(&b, &parse, Duration::from_secs(30)).map_err(|e| e.to_string())?;
        if !ran.passed() {
            return Err(format!("{} is not valid Python: {}", t.path, ran.output.trim()));
        }
    }
    let paths: Vec<String> = tests.iter().map(|t| t.path.clone()).collect();
    match run_tests(&b, &paths).iter().find(|o| o.passed) {
        Some(o) => Err(format!("{} passes with no code at all, so it asks for nothing", o.path)),
        None => Ok(()),
    }
}

/// The project: the owner prompt with the specification after it, and the
/// suite; and what the owner is to read before approving it.
fn write(project: &Path, prompt: &str, files: &[Edit]) -> Result<String, String> {
    let text = |f: &Edit| String::from_utf8_lossy(&f.content).into_owned();
    let spec = files.iter().find(|f| f.path == "SPEC.md").map(text).unwrap_or_default();
    fs::create_dir_all(project.join("tests/sealed")).map_err(|e| e.to_string())?;
    fs::write(project.join("PROMPT"), format!("{prompt}\n\n{spec}")).map_err(|e| e.to_string())?;
    let seals: Vec<(String, String)> =
        suite(files).iter().map(|f| (f.path.clone(), text(f))).collect();
    for (path, t) in &seals {
        fs::write(project.join(path), t).map_err(|e| e.to_string())?;
    }
    let mut out: String = seals.iter().map(|(p, t)| format!("--- {p}\n{t}\n")).collect();
    out.push_str(&format!("root    {}\n", String::from_utf8_lossy(&hex(&seal_root_of(&seals)))));
    Ok(out)
}

/// The test files of an answer: Python files directly in tests/sealed/.
fn suite(files: &[Edit]) -> Vec<&Edit> {
    let named = |p: &str| p.strip_prefix("tests/sealed/test_").is_some_and(|n| !n.contains('/'));
    files.iter().filter(|f| named(&f.path) && f.path.ends_with(".py")).collect()
}
