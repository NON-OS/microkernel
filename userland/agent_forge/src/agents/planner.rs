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

//! What a planner is told: the prompt, its sealed tests and the folders of
//! the code it starts from, if any; it answers with the tasks, which the
//! forge completes into a graph and reads back. A graph the reader refuses
//! goes back to the planner with the line and the reason.

use crate::engine::Message;

const RULES: &str = "You are a planning agent. Split the project into one to four small tasks \
that together make every sealed test pass, and answer with nothing but lines of these forms:\n\
task <id> <title>\n\
writes <id> <folder>\n\
proves <id> <sealed test path>\n\
after <id> <id of a task that must be done first>\n\
An id is lower-case letters, digits and - only, and every line names a task by its id. A folder \
is a relative path such as src or src/app; no task may write tests/sealed. Every sealed test is \
proved by exactly one task. Python code goes under src/. A small project is one task.";

/// A worked exchange shown before the real one: a model follows a format it
/// has seen answered far more closely than one it has only been told of. It
/// is one task, as most projects are; a model copies the lines it is shown,
/// and an `after` line shown here was copied into plans with no such task.
const EXAMPLE_ASKED: &str = "Project: a Python module wordcount with count_words(text).\n\n\
Sealed tests: tests/sealed/test_wordcount.py";
const EXAMPLE_ANSWER: &str = "task wordcount the word counting module\n\
writes wordcount src\n\
proves wordcount tests/sealed/test_wordcount.py";

/// Folders of existing code listed at most.
const FOLDERS_MAX: usize = 40;

/// The conversation of the planner; `refused` is its last answer and why the
/// graph it made was refused, shown as the exchange it was.
pub fn planner(
    prompt: &str,
    sealed: &[(String, String)],
    folders: &[String],
    refused: Option<(&str, &str)>,
) -> Vec<Message> {
    let paths: Vec<&str> = sealed.iter().map(|(p, _)| p.as_str()).collect();
    let mut u = format!("Project: {prompt}\n\nSealed tests: {}\n", paths.join(", "));
    if !folders.is_empty() {
        u.push_str("\nThe project changes existing code; tasks write in its folders. They are:\n");
        folders.iter().take(FOLDERS_MAX).for_each(|f| u.push_str(&format!("{f}\n")));
        if folders.len() > FOLDERS_MAX {
            u.push_str(&format!("and {} more\n", folders.len() - FOLDERS_MAX));
        }
    }
    for (path, text) in sealed {
        u.push_str(&format!("\n{path}:\n```\n{text}```\n"));
    }
    let mut out = vec![
        Message::system(RULES),
        Message::user(EXAMPLE_ASKED),
        Message::assistant(EXAMPLE_ANSWER),
        Message::user(u),
    ];
    if let Some((answer, why)) = refused {
        out.push(Message::assistant(answer));
        out.push(Message::user(format!(
            "That plan was refused: {why}. Write the whole plan again, as lines only."
        )));
    }
    out
}
