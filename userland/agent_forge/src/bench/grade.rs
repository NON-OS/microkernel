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

//! A shipped package graded on its own: its tree, laid out afresh, with the
//! sealed tests as they were sealed put back over it, every sealed test run
//! in a box. The word of the forge that it shipped green is not taken for it.
//! What the tasks of the run spent is read from its log the same way.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use agent_graph::encode::graph_hash;
use agent_graph::event::read_log;
use agent_graph::replay::Project;
use agent_graph::{parse, Unit};

use crate::check::run_tests;
use crate::jail::Boxed;
use crate::tree::{clear, Tree};

/// How many of the sealed tests pass on the package in `run`, and how many
/// there are. A run with no package passes none.
pub fn grade(
    run: &Path,
    seals: &[(String, String)],
    tools: &[PathBuf],
) -> Result<(usize, usize), String> {
    let shipped = run.join("package/tree");
    if !shipped.is_dir() {
        return Ok((0, seals.len()));
    }
    let mut tree = Tree::read(&shipped).map_err(|e| e.to_string())?;
    seals.iter().for_each(|(p, t)| {
        tree.files.insert(p.clone(), t.clone().into_bytes());
    });
    let (wt, stage) = (run.join("grade/tree"), run.join("grade/box"));
    // A grade from an earlier pass is replaced whole.
    clear(&run.join("grade")).map_err(|e| e.to_string())?;
    tree.write(&wt).map_err(|e| e.to_string())?;
    fs::create_dir_all(&stage).map_err(|e| e.to_string())?;
    let paths: Vec<String> = seals.iter().map(|(p, _)| p.clone()).collect();
    let outcomes =
        run_tests(&Boxed { stage: &stage, worktree: &wt, writes: &[], added: None, tools }, &paths);
    Ok((outcomes.iter().filter(|o| o.passed).count(), seals.len()))
}

/// The tokens the tasks of the run used, from its log: none when the run made no
/// plan, and an error when it has a plan whose log cannot be read back.
pub fn tokens(dir: &Path) -> Result<u64, String> {
    let text = match fs::read(dir.join("graph.txt")) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(format!("graph.txt: {e}")),
    };
    let log = fs::read(dir.join("log.ntge")).map_err(|e| format!("log.ntge: {e}"))?;
    let g = parse(&text).map_err(|e| format!("graph.txt:{}: {}", e.line, e.why))?;
    let records =
        read_log(graph_hash(&g), &log).map_err(|(seq, why)| format!("record {seq}: {why}"))?;
    let p = Project::replay(&g, &records).map_err(|r| format!("record {}: {}", r.seq, r.why))?;
    Ok(p.runs.iter().map(|r| r.used.get(Unit::Tokens)).sum())
}
