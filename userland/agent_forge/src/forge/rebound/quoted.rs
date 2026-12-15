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

//! The message of a caught KeyError written out with str(). KeyError shows
//! its key as a repr, so str(KeyError("not found")) is "'not found'", with
//! the quotes, and an answer built from it carries them: the test compares
//! {"error": "'not found'"} with {"error": "not found"} and the report
//! shows only the two values. Benchmark project 41-kv-store failed this
//! way in a tier 5 run. The note names the line of the code that writes
//! the message and the message the test got. The files of the coder are
//! read as text, never run.

use crate::tree::Change;

/// For each line of a written Python file that writes out a caught
/// KeyError, when the report shows a text in quotes inside quotes, a
/// sentence for the next attempt; nothing otherwise.
pub fn quoted(changes: &[Change], report: &str) -> String {
    let Some(got) = report.lines().find_map(inner) else { return String::new() };
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let lines: Vec<&str> = text.lines().collect();
        for (at, line) in written(&lines) {
            out.push_str(&format!(
                "\nIn {}, line {}, `{}` writes out a caught KeyError, and KeyError gives its \
                 message in quotes: str(KeyError(\"{got}\")) is \"'{got}'\", which is what the \
                 test got. Write the text itself, as e.args[0], or raise another error, as \
                 LookupError, whose message has no quotes.\n",
                c.path,
                at + 1,
                line.trim()
            ));
        }
    }
    out
}

/// The text of the first `"'text'"` on a line of the report: a text in
/// single quotes inside double quotes, as a repr of a KeyError message.
fn inner(line: &str) -> Option<&str> {
    let (_, rest) = line.split_once("\"'")?;
    let (text, _) = rest.split_once("'\"")?;
    (!text.is_empty() && !text.contains(['\'', '"'])).then_some(text)
}

/// (index, line) of each line inside an `except` that catches KeyError as
/// a name and writes that name out with str() or in an f-string.
fn written<'a>(lines: &[&'a str]) -> Vec<(usize, &'a str)> {
    let mut found = Vec::new();
    let mut caught: Option<(usize, String)> = None;
    for (at, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        let deep = line.len() - t.len();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if caught.as_ref().is_some_and(|(d, _)| deep <= *d) {
            caught = None;
        }
        if let Some((_, name)) = &caught {
            if line.contains(&format!("str({name})")) || line.contains(&format!("{{{name}}}")) {
                found.push((at, *line));
            }
        }
        if t.starts_with("except") && t.contains("KeyError") {
            let name = t.rsplit_once(" as ").map(|(_, n)| n.trim_end_matches(':').trim());
            caught = name.filter(|n| !n.is_empty()).map(|n| (deep, n.to_string()));
        }
    }
    found
}
