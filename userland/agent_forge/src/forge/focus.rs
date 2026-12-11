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

//! The failed checks of a shell test, as the test makes them. A shell
//! suite reports a failed check by its name, with what it expected and
//! what it got; what the check ran is some lines of the sealed test the
//! coder was shown whole, far above. A small model does not always find
//! them again, so the report of a failed attempt ends with those lines:
//! for each check named `FAIL - <name>`, the line of the sealed test that
//! holds the name between quotes, and the lines right above it.

/// The most checks shown, and the most lines above the one that names a
/// check.
const MOST: usize = 3;
const ABOVE: usize = 3;

/// What to add to `report` for the checks it names as failed that a shell
/// file of `sealed` (path and text) makes; nothing when it names none.
pub fn focus(sealed: &[(String, String)], report: &str) -> String {
    let mut blocks: Vec<String> = Vec::new();
    let failed = report.lines().filter_map(|l| l.trim_start().strip_prefix("FAIL - "));
    for name in failed {
        let tests = sealed.iter().filter(|(path, _)| path.ends_with(".sh"));
        let Some(block) = tests.into_iter().find_map(|(_, text)| made(text, name)) else {
            continue;
        };
        if !blocks.contains(&block) {
            blocks.push(block);
        }
        if blocks.len() == MOST {
            break;
        }
    }
    if blocks.is_empty() {
        return String::new();
    }
    format!("\nThe checks that failed, as the sealed test makes them:\n{}\n", blocks.join("\n\n"))
}

/// The lines of `test` that make the check `name`: the first line that
/// holds the name between quotes and the lines right above it, up to a
/// blank line and `ABOVE` at most. A report may follow the name with more
/// in brackets, so the name up to its first ` (` is looked for as well.
fn made(test: &str, name: &str) -> Option<String> {
    let lines: Vec<&str> = test.lines().collect();
    let short = name.split_once(" (").map_or(name, |(first, _)| first);
    let holds = |l: &str, n: &str| {
        !n.is_empty() && (l.contains(&format!("\"{n}\"")) || l.contains(&format!("'{n}'")))
    };
    let at = lines.iter().position(|l| holds(l, name) || holds(l, short))?;
    let above = (at.saturating_sub(ABOVE)..at).rev();
    let first = above.take_while(|k| !lines[*k].trim().is_empty()).last().unwrap_or(at);
    Some(lines[first..=at].join("\n"))
}
