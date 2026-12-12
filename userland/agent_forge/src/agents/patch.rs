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
//! followed by a fenced block of one or more hunks,
//!
//! ```text
//! <<<<<<< SEARCH
//! lines as they are in the file
//! =======
//! the lines that replace them
//! >>>>>>> REPLACE
//! ```
//!
//! A hunk applies only where its search lines occur exactly once in the
//! file as the hunks before it left it, as whole lines (`shift`), so an edit never lands where the
//! model did not mean; one that does not is no edit, and the file stays as
//! it was. Writing a changed function this way costs its lines, not
//! those of the file. A hunk whose `>>>>>>> REPLACE` line is missing ends
//! where the next hunk opens or its fence closes; one whose `=======` line
//! is missing splits at its `>>>>>>> REPLACE` line when lines follow it.
//! A block with no such hunk is read as a unified diff (`unified`).

use super::blocks::blocks;
use super::shift::place;
use super::unified::unified;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Patch {
    pub path: String,
    /// (search, replace), each whole lines ending in a newline.
    pub hunks: Vec<(String, String)>,
}

const SEARCH: &str = "<<<<<<< SEARCH";
const SPLIT: &str = "=======";
const REPLACE: &str = ">>>>>>> REPLACE";

pub fn patches(answer: &str) -> Vec<Patch> {
    let mut out: Vec<Patch> = Vec::new();
    for (path, body) in blocks(answer) {
        let hunks = Some(hunks(&body)).filter(|h| !h.is_empty()).unwrap_or_else(|| unified(&body));
        if !hunks.is_empty() {
            match out.iter_mut().find(|p| p.path == path) {
                Some(p) => p.hunks.extend(hunks),
                None => out.push(Patch { path, hunks }),
            }
        }
    }
    out
}

/// Each path of the `EDIT:` blocks that hold no hunk of either form, where
/// no other block for the path holds one, with the lines of its last such
/// block: an answer that changes nothing there, unless the file is new.
pub fn hunkless(answer: &str) -> Vec<(String, String)> {
    let read = patches(answer);
    let mut out: Vec<(String, String)> = Vec::new();
    for (path, body) in blocks(answer) {
        if !read.iter().any(|p| p.path == path) {
            let text = body.iter().map(|l| format!("{l}\n")).collect();
            out.retain(|(p, _)| *p != path);
            out.push((path, text));
        }
    }
    out
}

fn hunks(body: &[&str]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut i = 0;
    let at = |from: usize, to: usize, mark: &str| (from..to).find(|k| body[*k].trim_end() == mark);
    while let Some(s) = at(i, body.len(), SEARCH) {
        // A hunk ends where the next opens or the fence closes. One with no
        // `=======` line splits at its `>>>>>>> REPLACE` line when lines
        // follow it, and one left open loses its blank lines at the end.
        let next = at(s + 1, body.len(), SEARCH).unwrap_or(body.len());
        i = next;
        let (m, shut) = match at(s + 1, next, SPLIT) {
            Some(m) => (m, at(m + 1, next, REPLACE)),
            None => match at(s + 1, next, REPLACE) {
                Some(r) if body[r + 1..next].iter().any(|l| !l.trim().is_empty()) => (r, None),
                _ => continue,
            },
        };
        let mut e = shut.unwrap_or(next);
        while shut.is_none() && e > m + 1 && body[e - 1].trim().is_empty() {
            e -= 1;
        }
        let joined = |part: &[&str]| part.iter().map(|l| format!("{l}\n")).collect::<String>();
        out.push((joined(&body[s + 1..m]), joined(&body[m + 1..e])));
    }
    out
}

/// The file `old` with `hunks` applied in order, or the index of the first
/// hunk whose search lines do not name one place (`shift`) or are empty.
pub fn patched(old: &str, hunks: &[(String, String)]) -> Result<String, usize> {
    let mut text = old.to_string();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    for (k, (search, replace)) in hunks.iter().enumerate() {
        let Some((at, new)) = place(&text, search, replace).filter(|_| !search.is_empty()) else {
            return Err(k);
        };
        text.replace_range(at, &new);
    }
    if !old.ends_with('\n') && text.ends_with('\n') && !old.is_empty() {
        text.pop();
    }
    Ok(text)
}
