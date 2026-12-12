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
//! The edits a model made to files that exist: each `EDIT: <path>` line
//! An EDIT block written as a unified diff, the form of `diff -u` and `git
//! diff`, in place of SEARCH and REPLACE lines. A model trained on patches
//! writes one, and read as hunks of the other form it is no edit at all:
//! benchmark project 45-message-board lost a file that way, with nothing
//! told. Each `@@` hunk becomes one search and replace pair: its context
//! and `-` lines are searched for, its context and `+` lines replace them.
//! The line numbers of the `@@` line are not used, so the hunk lands only
//! where its lines occur once (`patch::patched`), as any other hunk does.

/// The (search, replace) pairs of the `@@` hunks in `body`; none when it
/// holds no `@@` line. The `---` and `+++` lines that name the files before
/// the first hunk are not part of any hunk.
pub fn unified(body: &[&str]) -> Vec<(String, String)> {
    let starts: Vec<usize> = (0..body.len()).filter(|k| body[*k].starts_with("@@")).collect();
    let ends = starts.iter().skip(1).copied().chain([body.len()]);
    starts.iter().zip(ends).map(|(s, e)| pair(&body[s + 1..e])).collect()
}

/// One hunk as (search, replace). A line with no mark, empty or not, is
/// read as context, since a model often drops the space that marks one;
/// the blank lines that end the hunk are not its lines.
fn pair(lines: &[&str]) -> (String, String) {
    let end = lines.iter().rposition(|l| !l.trim().is_empty()).map_or(0, |k| k + 1);
    let (mut search, mut replace) = (String::new(), String::new());
    for line in &lines[..end] {
        let mut chars = line.chars();
        match chars.next() {
            Some('-') => search.push_str(&format!("{}\n", chars.as_str())),
            Some('+') => replace.push_str(&format!("{}\n", chars.as_str())),
            Some('\\') => {}
            Some(' ') => {
                search.push_str(&format!("{}\n", chars.as_str()));
                replace.push_str(&format!("{}\n", chars.as_str()));
            }
            _ => {
                search.push_str(&format!("{line}\n"));
                replace.push_str(&format!("{line}\n"));
            }
        }
    }
    (search, replace)
}
