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

use std::fs;
use std::path::{Path, PathBuf};

use crate::check::run_tests;
use crate::jail::Boxed;
use crate::tree::Tree;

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
    let _ = fs::remove_dir_all(run.join("grade"));
    tree.write(&wt).map_err(|e| e.to_string())?;
    fs::create_dir_all(&stage).map_err(|e| e.to_string())?;
    let paths: Vec<String> = seals.iter().map(|(p, _)| p.clone()).collect();
    let outcomes =
        run_tests(&Boxed { stage: &stage, worktree: &wt, writes: &[], added: None, tools }, &paths);
    Ok((outcomes.iter().filter(|o| o.passed).count(), seals.len()))
}
