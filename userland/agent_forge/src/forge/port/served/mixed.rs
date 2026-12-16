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

//! Text compared with bytes. A line decoded to a str and then compared
//! with a bytes literal, as `data = line.decode('utf-8')` and then
//! `if data == b'\n':`, is never equal, so the branch it guards never
//! runs, and Python says nothing of it (benchmark project 44-line-server,
//! attempt four of a run: the branch meant to answer an empty line never
//! ran, and the coder was told only that the error was the same). The
//! files of the coder are read as text, never run.

use crate::tree::Change;

/// Each written Python line that compares a name decoded to a str with
/// a bytes literal; nothing otherwise.
pub fn mixed(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py") && !c.path.starts_with("tests/")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let mut decoded: Vec<(&str, usize)> = Vec::new();
        for (code, n) in text.lines().map(str::trim).zip(1..) {
            if let Some((name, at)) = decoded.iter().find(|(name, _)| compares(code, name)) {
                out.push_str(&format!(
                    "\nIn {}, line {n}, `{code}` compares {name} with bytes, but line {at} \
                     decoded {name} to a str, and a str never equals bytes, so this test never \
                     holds as written. Compare {name} with a str, as {name} == '\\n', or test \
                     the bytes before they are decoded.\n",
                    c.path
                ));
            }
            let Some((name, value)) = code.split_once(" = ") else { continue };
            decoded.retain(|(known, _)| *known != name);
            if value.contains(".decode(") && !value.contains(".encode(") {
                decoded.push((name, n));
            }
        }
    }
    out
}

/// Whether a line compares `name`, as a whole name, with a bytes literal.
fn compares(code: &str, name: &str) -> bool {
    ["==", "!="].iter().any(|op| {
        ["b'", "b\""].iter().any(|lit| {
            let with = format!("{name} {op} {lit}");
            code.match_indices(&with).any(|(at, _)| {
                let before = code[..at].chars().next_back();
                !before.is_some_and(|ch| ch.is_alphanumeric() || ch == '_' || ch == '.')
            })
        })
    })
}
