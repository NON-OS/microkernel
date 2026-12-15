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

//! A loop that sends an answer and then breaks under no if. The loop over
//! the lines of a connection ends after its first pass, so the server
//! answers one line and reads no more: benchmark project 44-line-server,
//! attempt six of a run, put `conn.close()` and `break` at the end of the
//! body of `for line in f:` and not under the `if` of QUIT. As the file of
//! the connection still held the socket, the code after the loop sent the
//! same answer again, and the test read the answer to its first request
//! where it wanted the second. A loop that breaks at once to take a first
//! item sends nothing and is left alone. The files of the coder are read
//! as text, never run.

use crate::tree::Change;

/// Each such break in the written Python files, as a sentence for the
/// next attempt; nothing when there is none.
pub fn once(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let lines: Vec<&str> = text.lines().collect();
        for (head, end) in broken(&lines) {
            out.push_str(&format!(
                "\nIn {}, line {}, `break` stands in the body of the loop at line {}, `{}`, \
                 under no if: the loop ends after its first pass, so it answers one line and \
                 the lines after it get no answer. Put the break under the if of the one case \
                 that ends the loop, as the command that closes the connection.\n",
                c.path,
                end + 1,
                head + 1,
                lines[head].trim()
            ));
        }
    }
    out
}

/// (loop line, break line) of each loop whose body sends with .send,
/// .sendall or .write and then breaks at the indent of the body.
fn broken(lines: &[&str]) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    for (head, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        let looped = ["for ", "async for ", "while "].iter().any(|k| t.starts_with(k));
        if !looped || !t.trim_end().ends_with(':') {
            continue;
        }
        let (outer, mut body, mut sent) = (indent(line), None, false);
        for (at, l) in lines.iter().enumerate().skip(head + 1) {
            let t = l.trim();
            if t.is_empty() || t.starts_with('#') {
                continue;
            }
            if indent(l) <= outer {
                break;
            }
            let deep = *body.get_or_insert(indent(l));
            if t == "break" && indent(l) == deep && sent {
                found.push((head, at));
                break;
            }
            sent |= [".sendall(", ".send(", ".write("].iter().any(|s| t.contains(s));
        }
    }
    found
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}
