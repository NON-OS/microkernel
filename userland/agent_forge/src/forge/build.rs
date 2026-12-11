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

//! Building a project kept as an ordinary folder (`folder.rs`): the agents
//! start from the code the folder holds now, run under `.forge/`, and what
//! a shipped run changed is written back beside the tests. A run that does
//! not ship leaves the folder as it was.

use std::fs;
use std::path::{Path, PathBuf};

use agent_graph::hash::seal_root;
use agent_graph::parse;

use super::config::Config;
use super::folder::{code_of, keep_approved, lay_out, next_run};
use super::hall::{run_shown, HALL};
use super::run::{run_project, Order, Outcome};
use super::setup::start;
use crate::check::run_tests;
use crate::cli::{read_project, seal_root_of};
use crate::engine::Engine;
use crate::jail::Boxed;
use crate::purse::Keyring;
use crate::tree::clear;

/// What building a folder came to.
#[derive(Debug)]
pub enum Built {
    /// Every sealed test passes on the folder as it is: no agent was asked.
    Green,
    /// The run in `run` ended; when it shipped, `wrote` is each path of the
    /// folder it wrote or removed.
    Ran { outcome: Outcome, run: PathBuf, wrote: Vec<String> },
}

/// The name a folder gives its project: what a task graph takes as one,
/// 1 to 64 of a-z, 0-9 and `-`.
pub fn project_name(folder: &Path) -> String {
    let name = folder.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let kept = |c: char| if c.is_ascii_lowercase() || c.is_ascii_digit() { c } else { '-' };
    let name: String = name.chars().map(kept).take(64).collect();
    let name = name.trim_matches('-');
    if name.is_empty() {
        "project".into()
    } else {
        name.into()
    }
}

/// Builds the project in `folder`, whose sealed tests `approver` approved.
pub fn build_folder<E: Engine>(
    engine: &mut E,
    keyring: &mut dyn Keyring,
    cfg: &Config,
    folder: &Path,
    approver: [u8; 32],
) -> Result<Built, String> {
    let (prompt, seals) = read_project(folder)?;
    let base = code_of(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let name = project_name(folder);
    let order = Order { project: &name, prompt: &prompt, seals: &seals, approver, base: &base };
    keep_approved(folder, &seal_root_of(&seals)).map_err(|e| e.to_string())?;
    if green(folder, &order, cfg)? {
        return Ok(Built::Green);
    }
    let run = next_run(folder);
    // The plan the hall showed is built when it was made for these tests;
    // tests the user changed since are planned for afresh.
    let shown = fs::read(folder.join(HALL).join("graph.txt")).ok();
    let same = shown.and_then(|g| parse(&g).ok()).map(|g| seal_root(&g.seals));
    let outcome = match same == Some(seal_root_of(&seals)) {
        true => run_shown(engine, keyring, cfg, (folder, &run), &order),
        false => run_project(engine, keyring, cfg, &run, &order),
    }
    .map_err(|e| e.to_string())?;
    let wrote = match outcome.shipped {
        true => lay_out(folder, &start(&order), &run).map_err(|e| e.to_string())?,
        false => Vec::new(),
    };
    Ok(Built::Ran { outcome, run, wrote })
}

/// Whether every sealed test already passes on the code of the order, run
/// in the box: then there is nothing for an agent to do.
fn green(folder: &Path, order: &Order, cfg: &Config) -> Result<bool, String> {
    if order.base.files.is_empty() {
        return Ok(false);
    }
    cfg.tell("running the sealed tests on the folder as it is");
    let scratch = folder.join(".forge/check");
    let (wt, stage) = (scratch.join("tree"), scratch.join("box"));
    clear(&scratch).map_err(|e| e.to_string())?;
    start(order).write(&wt).map_err(|e| e.to_string())?;
    fs::create_dir_all(&stage).map_err(|e| e.to_string())?;
    let paths: Vec<String> = order.seals.iter().map(|(p, _)| p.clone()).collect();
    let b = Boxed { stage: &stage, worktree: &wt, writes: &[], added: None, tools: &cfg.tools };
    Ok(run_tests(&b, &paths).iter().all(|o| o.passed))
}
