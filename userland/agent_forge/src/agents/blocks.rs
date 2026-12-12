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
//! The `EDIT:` blocks of an answer: a line naming the file, then within
//! two lines a fence, and the lines up to the fence that closes it, or to
//! the end of the answer when none does.

/// (path, lines between the fences) of each `EDIT:` block, in order.
pub(super) fn blocks(answer: &str) -> Vec<(String, Vec<&str>)> {
    let lines: Vec<&str> = answer.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let Some(path) = super::edits::named_after(lines[i], "EDIT:") else {
            i += 1;
            continue;
        };
        let Some(open) =
            (i + 1..lines.len().min(i + 3)).find(|k| lines[*k].trim_start().starts_with("```"))
        else {
            i += 1;
            continue;
        };
        let close =
            (open + 1..lines.len()).find(|k| lines[*k].trim() == "```").unwrap_or(lines.len());
        out.push((path, lines[open + 1..close].to_vec()));
        i = close + 1;
    }
    out
}
