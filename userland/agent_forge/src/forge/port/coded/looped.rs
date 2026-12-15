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

//! The value of the loop of a test at which its check failed. A test that
//! checks each bad input in a loop stops at the first that fails, and
//! pytest prints the locals of that frame, so the value is in the report
//! but far below the status the note names (benchmark project
//! 45-message-board, attempt six of a run: four bad bodies, three answered
//! 400, and only {'author': 'a', 'text': 3} answered 201).

/// The loop names of the failed test, each with the value pytest printed
/// for it, as a sentence; nothing when the failed line is in no loop.
pub(super) fn looped(report: &str) -> String {
    let lines: Vec<&str> = report.lines().collect();
    let Some(at) = lines.iter().position(|l| l.starts_with('>')) else { return String::new() };
    let test = (lines[..at].iter().rev()).take_while(|l| !l.trim_start().starts_with("def test_"));
    let names: Vec<&str> = test
        .filter_map(|l| l.trim().strip_prefix("for ")?.split_once(" in ").map(|(n, _)| n))
        .flat_map(|n| n.split(',').map(str::trim))
        .collect();
    let held: Vec<String> = (names.iter())
        .filter_map(|n| {
            let value = lines[at..]
                .iter()
                .find_map(|l| l.strip_prefix(n)?.trim_start().strip_prefix("= "))?;
            Some(format!("{n} = {value}"))
        })
        .collect();
    match held.is_empty() {
        true => String::new(),
        false => format!(
            " The test checks it in a loop and failed at {}; each value before it in the loop \
             passed the same check, so compare this one with them.",
            held.join(", ")
        ),
    }
}
