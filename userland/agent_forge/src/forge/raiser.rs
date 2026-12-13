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

//! The line of the code of the coder that raised the error a test failed
//! with. A pytest report ends the frames of an error with
//! `<path>:<line>: <Error>`. When that path is a file the attempt wrote,
//! the cause is in that line or in the code that leads to it, and a small
//! model told to look for the cause somewhere else kept that line as it
//! was, attempt after attempt.

use crate::tree::Change;

/// What a repeated error raised in a file of `change` adds to the report:
/// the place, and the line with the branch that leads to it as the file
/// holds them (`led`). Nothing, when no frame of `report` is in such a
/// file.
pub fn raiser(change: &[Change], report: &str) -> Option<String> {
    let held = |(path, n, _): &(String, usize, String)| {
        let text = change.iter().find(|c| c.path == *path).and_then(|c| c.after.as_deref());
        let text = text.and_then(|t| core::str::from_utf8(t).ok());
        text.zip(n.checked_sub(1)).is_some_and(|(t, k)| t.lines().nth(k).is_some())
    };
    let (path, n, name) = (report.lines().rev().find_map(|l| pytest(l).filter(held)))
        .or_else(|| traced(change, report).filter(held))?;
    let text = change.iter().find(|c| c.path == path)?.after.as_deref()?;
    let lines: Vec<&str> = core::str::from_utf8(text).ok()?.lines().collect();
    let mut shown = led(&lines, n - 1);
    shown.push(n - 1);
    let quoted: String = shown
        .iter()
        .enumerate()
        .map(|(k, &i)| {
            let gap = k > 0 && shown[k - 1] + 1 < i;
            format!("{}    {}\n", if gap { "    ...\n" } else { "" }, lines[i])
        })
        .collect();
    Some(format!(
        "\nThis is the same error the attempt before failed with, and the code that was \
             written raises it: {path} line {n}, {name}:\n{quoted}The cause is in that line or in \
             the code that leads to it, for the input of the test: change it there.\n"
    ))
}

/// The place and error of a pytest line `<path>:<line>: <Error>`.
fn pytest(line: &str) -> Option<(String, usize, String)> {
    let (at, name) = line.trim().rsplit_once(": ")?;
    let named = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.';
    if name.is_empty() || !name.chars().all(named) {
        return None;
    }
    let (path, n) = at.rsplit_once(':')?;
    Some((path.to_string(), n.parse().ok()?, name.to_string()))
}

/// The last frame in a written file of a Python traceback the report
/// quotes, with the error the traceback ends with: a server thread prints
/// its own, and the test sees only a closed connection (benchmark project
/// 45-message-board, attempts four and five of a later run).
fn traced(change: &[Change], report: &str) -> Option<(String, usize, String)> {
    let (mut frame, mut found) = (None, None);
    for line in report.lines() {
        if let Some((path, rest)) =
            line.trim().strip_prefix("File \"").and_then(|l| l.split_once("\", line "))
        {
            let n = rest.split_once(", in ").and_then(|(n, _)| n.parse::<usize>().ok());
            let c = change.iter().find(|c| path.ends_with(&format!("/{}", c.path)));
            frame = c.zip(n).map(|(c, n)| (c.path.clone(), n)).or(frame);
        } else if let Some((name, _)) = line.split_once(": ").filter(|(e, _)| error(e)) {
            found = frame.take().map(|(path, n)| (path, n, name.to_string())).or(found);
        }
    }
    found
}

/// Whether a word names a Python error: `IndexError`, `json.JSONDecodeError`.
fn error(word: &str) -> bool {
    let bare = word.rsplit('.').next().unwrap_or(word);
    bare.ends_with("Error") || bare.ends_with("Exception")
}

/// The lines before line `at` (from 0) that lead to it: the branch it is
/// in, with the lines that head the branches before an `else` or `elif`
/// branch, as an error raised under a condition its input should not meet
/// has its cause in that condition. The line before, when it is in no branch.
fn led(lines: &[&str], at: usize) -> Vec<usize> {
    let indent = |i: usize| lines[i].len() - lines[i].trim_start().len();
    let up = |from: usize, most: usize| {
        (0..from).rev().find(|&i| !lines[i].trim().is_empty() && indent(i) <= most)
    };
    let before = || at.checked_sub(1).into_iter().collect();
    let Some(head) = indent(at).checked_sub(1).and_then(|most| up(at, most)) else {
        return before();
    };
    if lines[head].trim_start().starts_with("def ") {
        return before();
    }
    let chained = |i: usize| {
        let l = lines[i].trim_start();
        l.starts_with("else:") || l.starts_with("elif ")
    };
    let mut shown = vec![head];
    while chained(shown[shown.len() - 1]) {
        let Some(i) = up(shown[shown.len() - 1], indent(head)) else { break };
        shown.push(i);
    }
    shown.reverse();
    shown
}
