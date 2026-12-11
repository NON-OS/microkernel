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

//! A project kept as an ordinary folder its user can open and edit: the
//! prompt in `PROMPT`, the sealed tests under `tests/sealed/`, the code
//! beside them, the plan the user was shown in `hall/`, and everything the
//! forge keeps of its runs under `.forge/`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use agent_graph::hash::{hex, unhex};

use crate::tree::{changes, Tree};

/// The code the folder holds: every file but those of the project (`PROMPT`,
/// `BASE`, `hall/`, the sealed tests), anything under a name that starts
/// with a dot (`.forge`, `.git`) and what Python leaves in `__pycache__`.
pub fn code_of(folder: &Path) -> io::Result<Tree> {
    let mut tree = Tree::default();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.')
            || ["PROMPT", "BASE", "hall", "__pycache__"].contains(&name.as_str())
        {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_file() {
            tree.files.insert(name, fs::read(entry.path())?);
        } else if kind.is_dir() {
            let under = Tree::read(&entry.path())?.files.into_iter();
            tree.files.extend(under.map(|(p, b)| (format!("{name}/{p}"), b)));
        }
    }
    let ours = |p: &str| p.starts_with("tests/sealed/") || p.split('/').any(hidden);
    tree.files.retain(|p, _| !ours(p));
    Ok(tree)
}

fn hidden(part: &str) -> bool {
    part.starts_with('.') || part == "__pycache__"
}

/// Where the next run of the folder is kept: `.forge/run-N`, N one more
/// than the runs already there.
pub fn next_run(folder: &Path) -> PathBuf {
    let n = (1u32..).find(|n| !folder.join(format!(".forge/run-{n}")).exists()).unwrap_or(1);
    folder.join(format!(".forge/run-{n}"))
}

/// Writes what the shipped run in `run` changed from `start`, the tree it
/// began with, back into the folder, and returns each path it wrote or
/// removed. The sealed tests are never among them: no task can write them.
pub fn lay_out(folder: &Path, start: &Tree, run: &Path) -> io::Result<Vec<String>> {
    let shipped = Tree::read(&run.join("package/tree"))?;
    let mut out = Vec::new();
    for c in changes(start, &shipped) {
        let at = folder.join(&c.path);
        match &c.after {
            Some(bytes) => {
                at.parent().map(fs::create_dir_all).transpose()?;
                fs::write(&at, bytes)?;
            }
            None => fs::remove_file(&at)?,
        }
        out.push(c.path);
    }
    Ok(out)
}

/// The seal root the user last approved for the folder, if any.
pub fn approved(folder: &Path) -> Option<[u8; 32]> {
    unhex(fs::read_to_string(folder.join(".forge/approved")).ok()?.trim().as_bytes())
}

/// Keeps `root` as the seal root the user approved for the folder.
pub fn keep_approved(folder: &Path, root: &[u8; 32]) -> io::Result<()> {
    fs::create_dir_all(folder.join(".forge"))?;
    fs::write(folder.join(".forge/approved"), hex(root))
}
