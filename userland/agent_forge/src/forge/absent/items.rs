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

//! The keys of a dict that differ from what a test expects. pytest shows
//! them under "Left contains 1 more item:", and a small model shown that
//! alone, beside the full diff, gave the same extra key five attempts in a
//! row (benchmark project 32-dijkstra: distances kept an unreached node at
//! inf, and the test wants reached nodes alone). The call the test makes is
//! named with the keys it gave that the test does not expect, or lacks.

/// What a line of a report says, past the `E` pytest opens it with.
fn said(line: &str) -> &str {
    line.trim_start().strip_prefix('E').unwrap_or(line).trim()
}

/// The two sides of the `==` of the assertion a pytest report points at.
fn sides(line: &str) -> Option<(&str, &str)> {
    line.trim_start().strip_prefix('>')?.trim().strip_prefix("assert ")?.split_once(" == ")
}

/// For each dict a test compared to one it expects, the keys the call it
/// made gave beyond those expected or left out, as a sentence for the next
/// attempt.
pub fn items(report: &str) -> String {
    let lines: Vec<&str> = report.lines().collect();
    let mut out = String::new();
    let mut compared = None;
    for (k, line) in lines.iter().enumerate() {
        if let Some(pair) = sides(line) {
            compared = Some(pair);
        }
        let Some((left, right)) = compared else { continue };
        let Some(side) = said(line)
            .strip_prefix("Left contains ")
            .map(|_| true)
            .or_else(|| said(line).strip_prefix("Right contains ").map(|_| false))
        else {
            continue;
        };
        let Some(keys) = lines.get(k + 1).map(|l| said(l)).filter(|l| l.starts_with('{')) else {
            continue;
        };
        let literal = |s: &str| s.starts_with(['{', '[', '(', '"', '\'']);
        let (call, more) = match (literal(left), literal(right)) {
            (false, true) => (left, side),
            (true, false) => (right, !side),
            _ => continue,
        };
        let note = match more {
            true => format!(
                "\n`{call}` gives {keys} beside what the test expects, and the test wants none of \
                 them: leave them out of what it returns, as the project asks.\n"
            ),
            false => format!("\n`{call}` lacks {keys}, which the test expects it to give.\n"),
        };
        if !out.contains(&note) {
            out.push_str(&note);
        }
    }
    out
}
