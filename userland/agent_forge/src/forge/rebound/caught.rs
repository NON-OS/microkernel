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
//! A Python file that catches KeyError where no line of it reads a key
//! in a way that raises one. A lookup by `.get` gives None for a key that
//! is not there, so the except never runs and the code goes on with
//! None: benchmark project 25-csv-sum read the column by `row.get` and
//! put its error for an unknown column under `except KeyError`, and
//! printed 0.00 with status 0 in attempts five and six. The files of the
//! coder are read as text, never run.

use crate::tree::Change;

/// The types of Python a hint indexes by the type of what they hold.
const TYPES: [&str; 5] = ["dict", "frozenset", "list", "set", "tuple"];

/// For each written Python file that catches KeyError, reads by `.get`
/// and indexes nothing by a key, a sentence for the next attempt.
pub fn caught(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else {
            continue;
        };
        let code: Vec<&str> = text.lines().filter(|l| !l.trim().starts_with('#')).collect();
        let except = code.iter().find(|l| l.trim().starts_with("except") && l.contains("KeyError"));
        let get = code.iter().find(|l| l.contains(".get("));
        let (Some(except), Some(get)) = (except, get) else {
            continue;
        };
        if code.iter().any(|l| indexes(l)) {
            continue;
        }
        let given = if defaulted(get) { "its default" } else { "None" };
        out.push_str(&format!(
            "\n{} catches KeyError (`{}`), but no line of it reads a key in a way that \
             raises one: `{}` reads by .get, which gives {given} for a key that is not \
             there. So that except never runs, and the code goes on with {given}. Check for \
             the key where it is read, as `if name not in row:`, and fail there.\n",
            c.path,
            except.trim(),
            get.trim()
        ));
    }
    out
}

/// Whether the first `.get(` of a line passes a default, a second argument
/// at the top level of its parentheses.
fn defaulted(line: &str) -> bool {
    let Some((_, args)) = line.split_once(".get(") else { return false };
    let mut depth = 0;
    for c in args.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => return false,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => return true,
            _ => {}
        }
    }
    false
}

/// Whether a line indexes something by a key: a `[` right after a name,
/// a call or another index, with no type before it (as `Optional[str]` or
/// `list[dict]`) and no number or slice in it, which raise IndexError if
/// anything.
fn indexes(line: &str) -> bool {
    line.match_indices('[').any(|(at, _)| {
        let before = &line[..at];
        let word = before.rsplit(|c: char| !(c.is_alphanumeric() || c == '_')).next();
        let after = line[at + 1..].trim_start();
        before.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == ')' || c == ']')
            && !word.is_some_and(|w| w.starts_with(char::is_uppercase) || TYPES.contains(&w))
            && !after.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == ':')
    })
}
