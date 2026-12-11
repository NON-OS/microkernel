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

//! What a coder is told: the project, its one task, the sealed tests it must
//! turn green (read-only), the files of its own worktree and nothing else,
//! and why its last attempt failed.

use crate::engine::Message;
use crate::tree::{Change, Tree};

/// Files longer than this are shown by name only: the context is small.
const SHOW_MAX: usize = 6000;

const RULES: &str = "You are a coding agent working alone in a worktree, offline. \
You change the project only by writing whole files. You may write only inside the folders \
you are given; a write anywhere else is refused. The sealed tests are fixed: you cannot change \
them, so make the code pass them. Python code under src/ is importable by module name. \
Answer with each file you create or change, in full, as:\n\
FILE: path/to/file\n```\n<the whole file>\n```\n\
Write nothing else but a one-line note if you must.";

pub struct CoderBrief<'a> {
    pub prompt: &'a str,
    pub task: &'a str,
    pub writes: &'a [String],
    pub proves: &'a [(String, String)],
    pub tree: &'a Tree,
    pub failure: Option<&'a str>,
    /// How the agent may pay, when its owner lets it pay anyone.
    pub pay: Option<&'a str>,
}

pub fn coder(b: &CoderBrief) -> Vec<Message> {
    let mut u = format!(
        "Project: {}\n\nYour task: {}\n\nYou may write only in: {}\n{}",
        b.prompt,
        b.task,
        b.writes.join(", "),
        layout(b.writes)
    );
    for (path, text) in b.proves {
        u.push_str(&format!("\nSealed test you must make pass, {path}:\n```\n{text}```\n"));
    }
    let sealed: Vec<&str> = b.proves.iter().map(|(p, _)| p.as_str()).collect();
    let others: Vec<(&String, &Vec<u8>)> =
        b.tree.files.iter().filter(|(p, _)| !sealed.contains(&p.as_str())).collect();
    if !others.is_empty() {
        u.push_str("\nThe worktree now holds:\n");
    }
    for (path, bytes) in others {
        match bytes.len() <= SHOW_MAX {
            true => {
                u.push_str(&format!("\nFILE: {path}\n```\n{}```\n", String::from_utf8_lossy(bytes)))
            }
            false => u.push_str(&format!("\n{path} ({} bytes, not shown)\n", bytes.len())),
        }
    }
    if let Some(p) = b.pay {
        u.push_str(&format!("\n{p}\n"));
    }
    if let Some(f) = b.failure {
        u.push_str(&format!(
            "\nYour last attempt failed.\n{f}\nFix it: answer with the corrected files in full.\n"
        ));
    }
    vec![Message::system(RULES), Message::user(u)]
}

/// Where Python code in each folder imports from, since a model tends to
/// write a module beside its folder rather than in it.
fn layout(writes: &[String]) -> String {
    writes
        .iter()
        .filter_map(|f| f.strip_prefix("src/").filter(|m| !m.contains('/')))
        .map(|m| format!("(The Python package `{m}` is the file src/{m}/__init__.py.)\n"))
        .collect()
}

/// What an attempt wrote, for the next attempt to read beside its failure.
pub fn written(changes: &[Change]) -> String {
    let mut out = String::from("It wrote:\n");
    for c in changes {
        match &c.after {
            Some(b) => {
                out.push_str(&format!("FILE: {}\n```\n{}```\n", c.path, String::from_utf8_lossy(b)))
            }
            None => out.push_str(&format!("(removed {})\n", c.path)),
        }
    }
    out
}
