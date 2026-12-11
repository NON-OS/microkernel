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

//! A project as the owner gives it: a directory with its prompt in `PROMPT`
//! and its sealed tests under `tests/sealed/`.

use std::fs;
use std::path::Path;

use agent_graph::hash::{file, seal_root};
use agent_graph::Seal;

use crate::tree::Tree;

/// The prompt and every sealed test, by its path from the project root.
pub fn read_project(dir: &Path) -> Result<(String, Vec<(String, String)>), String> {
    let prompt = fs::read_to_string(dir.join("PROMPT"))
        .map_err(|e| format!("{}/PROMPT: {e}", dir.display()))?;
    let tests = Tree::read(&dir.join("tests/sealed"))
        .map_err(|e| format!("{}/tests/sealed: {e}", dir.display()))?;
    let mut seals = Vec::new();
    for (path, bytes) in tests.files {
        let text =
            String::from_utf8(bytes).map_err(|_| format!("tests/sealed/{path} is not UTF-8"))?;
        seals.push((format!("tests/sealed/{path}"), text));
    }
    if seals.is_empty() {
        return Err("a project seals at least one test".into());
    }
    Ok((prompt.trim().to_string(), seals))
}

/// The seal root the owner approves.
pub fn seal_root_of(seals: &[(String, String)]) -> [u8; 32] {
    let mut s: Vec<Seal> = seals
        .iter()
        .map(|(p, t)| Seal { path: p.clone().into_bytes(), hash: file(t.as_bytes()) })
        .collect();
    s.sort_by(|a, b| a.path.cmp(&b.path));
    seal_root(&s)
}
