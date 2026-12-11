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

//! The code a project starts from: its `BASE` file names paths in a
//! repository (`--repo`), one per line, files or folders, and the files the
//! repository tracks under them make the first green tree of the project. A
//! project with no `BASE` starts from its sealed tests alone.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::tree::Tree;

pub fn read_base(project: &Path, repo: Option<&Path>) -> Result<Tree, String> {
    let Ok(list) = fs::read_to_string(project.join("BASE")) else { return Ok(Tree::default()) };
    let repo = repo.ok_or("the project has a BASE; --repo names where it is from")?;
    let paths: Vec<&str> =
        list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    if let Some(bad) =
        paths.iter().find(|p| p.split('/').any(|s| s.is_empty() || s == "." || s == ".."))
    {
        return Err(format!("BASE: {bad} is not a path inside the repository"));
    }
    // What the repository tracks, not whatever else lies in its folders.
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["ls-files", "-z", "--"])
        .args(&paths)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!("git ls-files: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let mut tree = Tree::default();
    for file in out.stdout.split(|b| *b == 0).filter(|f| !f.is_empty()) {
        let name = String::from_utf8_lossy(file).into_owned();
        let bytes = fs::read(repo.join(&name)).map_err(|e| format!("{name}: {e}"))?;
        tree.files.insert(name, bytes);
    }
    if tree.files.is_empty() {
        return Err("BASE names nothing the repository tracks".into());
    }
    Ok(tree)
}
