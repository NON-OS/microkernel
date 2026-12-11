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

//! That a benchmark is fair: the sealed tests of each project pass on its
//! reference solution and fail on an empty tree, both run in the box the
//! agents' work is tested in.

use std::fs;
use std::path::{Path, PathBuf};

use crate::check::run_tests;
use crate::jail::Boxed;
use crate::tree::{clear, Tree};

use super::suite::BenchProject;

/// Whether the tests pass with the reference laid over them, and whether
/// they all fail without it. `scratch` is a folder the check may fill.
pub fn verify(
    p: &BenchProject,
    reference: &Path,
    scratch: &Path,
    tools: &[PathBuf],
) -> Result<(bool, bool), String> {
    let mut tree = Tree::read(reference).map_err(|e| format!("{}: {e}", reference.display()))?;
    let mut bare = Tree::default();
    for (path, text) in &p.seals {
        tree.files.insert(path.clone(), text.clone().into_bytes());
        bare.files.insert(path.clone(), text.clone().into_bytes());
    }
    let paths: Vec<String> = p.seals.iter().map(|(s, _)| s.clone()).collect();
    let run = |t: &Tree, name: &str| -> Result<Vec<bool>, String> {
        let (wt, stage) = (scratch.join(name).join("tree"), scratch.join(name).join("box"));
        // A check from an earlier pass is replaced whole.
        clear(&scratch.join(name)).map_err(|e| e.to_string())?;
        t.write(&wt).map_err(|e| e.to_string())?;
        fs::create_dir_all(&stage).map_err(|e| e.to_string())?;
        let b = Boxed { stage: &stage, worktree: &wt, writes: &[], added: None, tools };
        Ok(run_tests(&b, &paths).iter().map(|o| o.passed).collect())
    };
    let with = run(&tree, "reference")?;
    let without = run(&bare, "bare")?;
    Ok((with.iter().all(|p| *p), without.iter().all(|p| !*p)))
}
