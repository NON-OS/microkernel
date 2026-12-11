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

//! `forge apply <project> <run> --repo <repo>`: a shipped run changes
//! written back into the repository its project started from. Only files
//! under the project `BASE` paths are written, and only those the run
//! changed; the sealed tests stay the project. The run must have
//! shipped, and its log must replay.

use std::fs;
use std::path::Path;

use super::base::read_base;
use super::replay::replay;
use crate::tree::{changes, Tree};

pub fn apply(project: &Path, run: &Path, repo: &Path) -> Result<String, String> {
    let replayed = replay(run, false)?;
    if !replayed.contains("status Shipped") {
        return Err(format!("the run has not shipped:\n{replayed}"));
    }
    let base = read_base(project, Some(repo))?;
    let shipped = Tree::read(&run.join("package/tree")).map_err(|e| e.to_string())?;
    let list = fs::read_to_string(project.join("BASE")).map_err(|e| e.to_string())?;
    let roots: Vec<&str> =
        list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    let inside = |p: &str| roots.iter().any(|r| p == *r || p.starts_with(&format!("{r}/")));
    let mut out = String::new();
    for c in changes(&base, &shipped).into_iter().filter(|c| inside(&c.path)) {
        let at = repo.join(&c.path);
        match &c.after {
            Some(bytes) => {
                at.parent().map(fs::create_dir_all).transpose().map_err(|e| e.to_string())?;
                fs::write(&at, bytes).map_err(|e| e.to_string())?;
                out.push_str(&format!("wrote   {}\n", c.path));
            }
            None => {
                fs::remove_file(&at).map_err(|e| e.to_string())?;
                out.push_str(&format!("removed {}\n", c.path));
            }
        }
    }
    Ok(out)
}
