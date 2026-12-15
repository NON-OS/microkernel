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

//! What the lines after a path split read of it, for the path a test asked
//! for: each index with the part it holds, and each test of an index or
//! of the length with what it gives (benchmark project 46-counter-service,
//! attempt five of a later run: told that path_parts[2] is 'hits', it kept
//! `if len(path_parts) != 4 or path_parts[2] != 'incr':` and its 404).

use super::compared::compared;

/// A split read by index on the line that makes it.
const INDEXED: &str = "split('/')[";

/// What each index read off the split in `code` holds, and each index of
/// the list `code` binds that the `after` lines of its function read:
/// " parts[2] is 'hits'." and the like, then what each test of an index
/// against a string, or of the length against a number, gives for that
/// list: " So `parts[2] != 'incr'` is True."; nothing when none is read.
pub(super) fn read(after: &[&str], code: &str, list: &[String]) -> String {
    let (mut said, mut tested): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    for (at, _) in code.match_indices(INDEXED) {
        let index = code[at + INDEXED.len()..].split(']').next().unwrap_or("");
        said.extend(held("split('/')", index, list));
    }
    let name = code.split_once(" = ").map(|(n, _)| n.trim()).unwrap_or_default();
    let bound = !name.is_empty() && name.chars().all(|ch| ch.is_alphanumeric() || ch == '_');
    let after = if bound { after } else { &[] };
    for line in after.iter().take_while(|l| !l.starts_with("def ")) {
        for (at, _) in line.match_indices(&format!("{name}[")) {
            let joined = line[..at].chars().last();
            if joined.is_some_and(|ch| ch.is_alphanumeric() || ch == '_' || ch == '.') {
                continue;
            }
            let index = line[at + name.len() + 1..].split(']').next().unwrap_or("");
            let Some(part) = held(name, index, list) else { continue };
            if !said.contains(&part) {
                said.push(part);
            }
        }
        for test in compared(line, name, list) {
            if !tested.contains(&test) {
                tested.push(test);
            }
        }
    }
    let there =
        if said.is_empty() { String::new() } else { format!(" There {}.", said.join(", ")) };
    match tested.is_empty() {
        true => there,
        false => format!("{there} So {}.", tested.join(", ")),
    }
}

/// What index `index` of `list`, read as `of[index]`, holds; nothing when
/// the index is no number.
fn held(of: &str, index: &str, list: &[String]) -> Option<String> {
    let i = index.parse::<isize>().ok()?;
    let slot = if i < 0 { list.len() as isize + i } else { i };
    Some(match usize::try_from(slot).ok().and_then(|k| list.get(k)) {
        Some(p) => format!("{of}[{index}] is {p}"),
        None => format!("{of}[{index}] is past its end"),
    })
}
