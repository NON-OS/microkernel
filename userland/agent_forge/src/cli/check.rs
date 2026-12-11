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
//! `forge check <project> <scratch>`: the sealed tests of the project run on the
//! code it starts from, in the box the agents' work is tested in, so an
//! owner sees what they ask before approving them: a test that already
//! passes asks for nothing.

use std::fs;
use std::path::{Path, PathBuf};

use super::base::read_base;
use super::project::read_project;
use crate::check::run_tests;
use crate::jail::Boxed;
use crate::tree::clear;

pub fn check(
    project: &Path,
    repo: Option<&Path>,
    scratch: &Path,
    tools: &[PathBuf],
) -> Result<String, String> {
    let (_, seals) = read_project(project)?;
    let mut tree = read_base(project, repo)?;
    seals.iter().for_each(|(p, t)| {
        tree.files.insert(p.clone(), t.clone().into_bytes());
    });
    let (wt, stage) = (scratch.join("tree"), scratch.join("box"));
    // A check from an earlier pass is replaced whole.
    clear(scratch).map_err(|e| e.to_string())?;
    tree.write(&wt).map_err(|e| e.to_string())?;
    fs::create_dir_all(&stage).map_err(|e| e.to_string())?;
    let paths: Vec<String> = seals.iter().map(|(p, _)| p.clone()).collect();
    let b = Boxed { stage: &stage, worktree: &wt, writes: &[], added: None, tools };
    let mut out = String::new();
    for o in run_tests(&b, &paths) {
        out.push_str(&format!(
            "{} {}\n{}\n",
            if o.passed { "passes" } else { "fails " },
            o.path,
            o.output.trim_end()
        ));
    }
    Ok(out)
}
