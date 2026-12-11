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

//! What a tester is told: the task and the code that passes its sealed
//! tests; it writes more tests of the same behaviour, which run alongside
//! the sealed ones but are never part of the tree.

use crate::engine::Message;

const RULES: &str = "You are a testing agent. Write one small file of at most six short extra tests for the \
behaviour the task describes, written like the sealed test (the same language and test style), \
using only what the sealed test already shows the code exposes. Test only behaviour the task \
asks for. A .sh file is run by sh, which may be a strict POSIX shell. Answer only with the one file, \
under the name you are given, as:\n\
FILE: <name>\n```\n<the whole file>\n```\n/no_think";

pub fn tester(
    prompt: &str,
    task: &str,
    sealed: &[(String, String)],
    code: &str,
    name: &str,
) -> Vec<Message> {
    let mut u = format!("Project: {prompt}\n\nTask: {task}\n\nName your file {name}.\n");
    for (path, text) in sealed {
        u.push_str(&format!("\nSealed test {path}:\n```\n{text}```\n"));
    }
    u.push_str(&format!("\nThe code:\n{code}\n"));
    vec![Message::system(RULES), Message::user(u)]
}
