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

//! A tree as its regular files, each by its path from the root. Links and
//! other special files are not part of a tree: nothing a task makes can
//! point outside its worktree and be followed back in.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use agent_graph::hash::{file, tree};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tree {
    pub files: BTreeMap<String, Vec<u8>>,
}

impl Tree {
    pub fn read(root: &Path) -> io::Result<Tree> {
        let mut t = Tree::default();
        walk(root, "", &mut t.files)?;
        Ok(t)
    }

    /// The tree hash of abi/task_graph.md section 3.
    pub fn hash(&self) -> [u8; 32] {
        let entries: Vec<(&[u8], [u8; 32])> =
            self.files.iter().map(|(p, b)| (p.as_bytes(), file(b))).collect();
        tree(&entries)
    }

    /// Writes the tree into `root`, which must not exist yet.
    pub fn write(&self, root: &Path) -> io::Result<()> {
        fs::create_dir_all(root)?;
        for (path, bytes) in &self.files {
            let at = root.join(path);
            if let Some(dir) = at.parent() {
                fs::create_dir_all(dir)?;
            }
            fs::write(at, bytes)?;
        }
        Ok(())
    }

    pub fn get(&self, path: &str) -> Option<&[u8]> {
        self.files.get(path).map(Vec::as_slice)
    }
}

fn walk(dir: &Path, prefix: &str, out: &mut BTreeMap<String, Vec<u8>>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
        let kind = entry.file_type()?;
        if kind.is_dir() {
            walk(&entry.path(), &path, out)?;
        } else if kind.is_file() {
            out.insert(path, fs::read(entry.path())?);
        }
    }
    Ok(())
}
