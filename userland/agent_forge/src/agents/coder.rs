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
//! turn green (read-only), what of its own worktree fits (view.rs) and
//! nothing else, and why its last attempt failed.

use super::view::view;
use crate::engine::Message;
use crate::tree::{Change, Tree};

const RULES: &str = "You are a coding agent working alone in a worktree, offline. \
You change the project only by writing files and editing them. You may write only inside the folders \
you are given; a write anywhere else is refused. The sealed tests are fixed: you cannot change \
them, so make the code pass them. Python code under src/ is importable by module name. \
A .sh file is run by sh, which may be a strict POSIX shell: no [[ ]], (( )), arrays, ${var:i:n} or \
`function`. \
Answer with each file you create, in full, as:\n\
FILE: path/to/file\n```\n<the whole file>\n```\n\
and change a file that exists by its lines, as:\n\
EDIT: path/to/file\n```\n<<<<<<< SEARCH\n<lines exactly as they are in the file>\n=======\n\
<the lines that replace them>\n>>>>>>> REPLACE\n```\n\
with as many SEARCH/REPLACE hunks in the block as you need. Each SEARCH must occur in the file \
exactly once, so include enough lines to make it so. \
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

/// The task as the coder is told it. A plan of one task names it after a
/// part ("the lexer module") while its sealed tests are those of the whole project,
/// and a coder took the name at its word; so a lone task says it is the whole.
pub fn titled(title: &[u8], tasks: usize) -> String {
    let t = String::from_utf8_lossy(title);
    match tasks {
        1 => format!("{t} (this is the project's only task: write all of the project)"),
        _ => t.into_owned(),
    }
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
    let names = format!("{} {} {}", b.prompt, b.task, b.failure.unwrap_or_default());
    u.push_str(&view(b.tree, b.writes, &sealed, &names));
    if let Some(p) = b.pay {
        u.push_str(&format!("\n{p}\n"));
    }
    if let Some(f) = b.failure {
        u.push_str(&format!(
            "\nYour last attempt failed.\n{f}\nThe worktree is back where that attempt started, \
             so nothing it wrote is kept. Fix it: answer with every file the task needs, \
             in full, the ones that were right as well.\n"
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
