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
//! The part of a worktree a coder is shown. The context of a model is small and
//! a repository is not, so files are shown whole within a budget: first the
//! ones the prompt, the task or the last failure names, then the task
//! folders, then the rest; the files left out are listed by name.

use crate::tree::Tree;

/// Files longer than this are shown by name only.
const FILE_MAX: usize = 6000;
/// All the file text shown at most, in bytes.
const BUDGET: usize = 12_000;
/// Names listed at most when files are left out.
const NAMES_MAX: usize = 60;

/// The worktree as the coder reads it, sealed tests aside.
pub fn view(tree: &Tree, writes: &[String], sealed: &[&str], names: &str) -> String {
    let named = |p: &str| {
        names.contains(p)
            || p.rsplit('/').next().is_some_and(|f| f.contains('.') && names.contains(f))
    };
    let inside = |p: &str| writes.iter().any(|w| p.starts_with(&format!("{w}/")));
    let mut files: Vec<(&String, &Vec<u8>)> =
        tree.files.iter().filter(|(p, _)| !sealed.contains(&p.as_str())).collect();
    files.sort_by_key(|(p, _)| (!named(p), !inside(p)));
    if files.is_empty() {
        return String::new();
    }
    let (mut out, mut left, mut spent) =
        (String::from("\nThe worktree now holds:\n"), Vec::new(), 0);
    for (path, bytes) in files {
        if bytes.len() <= FILE_MAX && spent + bytes.len() <= BUDGET {
            spent += bytes.len();
            out.push_str(&format!("\nFILE: {path}\n```\n{}```\n", String::from_utf8_lossy(bytes)));
        } else {
            left.push(format!("{path} ({} bytes)", bytes.len()));
        }
    }
    if !left.is_empty() {
        out.push_str("\nAlso in the worktree, not shown:\n");
        left.iter().take(NAMES_MAX).for_each(|n| out.push_str(&format!("{n}\n")));
        if left.len() > NAMES_MAX {
            out.push_str(&format!("and {} more files\n", left.len() - NAMES_MAX));
        }
    }
    out
}
