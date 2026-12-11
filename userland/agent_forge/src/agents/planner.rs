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

//! What a planner is told: the prompt and its sealed tests; it answers with
//! the tasks, which the forge completes into a graph and reads back. A graph
//! the reader refuses goes back to the planner with the line and the reason.

use crate::engine::Message;

const RULES: &str = "You are a planning agent. Split the project into a few small tasks \
(one to four) that together make every sealed test pass. Answer only with lines of these forms:\n\
task <id> <title>\n\
writes <id> <folder>\n\
proves <id> <sealed test path>\n\
after <id> <id of a task that must be done first>\n\
Ids are lower-case letters, digits and -. A folder is a relative path such as src or \
src/app; no task may write the tests/sealed folder. Every sealed test must be proved by \
exactly one task. Python code goes under src/. For example, for sealed tests \
tests/sealed/test_store.py and tests/sealed/test_api.py an answer is:\n\
task store the storage module\n\
writes store src/store\n\
proves store tests/sealed/test_store.py\n\
task api the HTTP API over the store\n\
after api store\n\
writes api src/api\n\
proves api tests/sealed/test_api.py\n\
A small project is one task:\n\
task build the whole project\n\
writes build src\n\
proves build tests/sealed/test_x.py";

pub fn planner(prompt: &str, sealed: &[(String, String)], refused: Option<&str>) -> Vec<Message> {
    let mut u = format!("Project: {prompt}\n");
    for (path, text) in sealed {
        u.push_str(&format!("\nSealed test {path}:\n```\n{text}```\n"));
    }
    if let Some(why) = refused {
        u.push_str(&format!("\nYour last plan was refused: {why}\nWrite it again.\n"));
    }
    vec![Message::system(RULES), Message::user(u)]
}
