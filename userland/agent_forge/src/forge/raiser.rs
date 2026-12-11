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
/// the place, and the line with the one before it as the file holds them.
/// Nothing, when no frame of `report` is in such a file.
pub fn raiser(change: &[Change], report: &str) -> Option<String> {
    report.lines().rev().find_map(|line| {
        let (at, name) = line.trim().rsplit_once(": ")?;
        let named = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.';
        if name.is_empty() || !name.chars().all(named) {
            return None;
        }
        let (path, n) = at.rsplit_once(':')?;
        let n: usize = n.parse().ok()?;
        let text = change.iter().find(|c| c.path == path)?.after.as_deref()?;
        let lines: Vec<&str> = core::str::from_utf8(text).ok()?.lines().collect();
        let raised = lines.get(n.checked_sub(1)?)?;
        let before = n.checked_sub(2).and_then(|i| lines.get(i));
        let quoted: String =
            before.into_iter().chain([raised]).map(|l| format!("    {l}\n")).collect();
        Some(format!(
            "\nThis is the same error the attempt before failed with, and the code that was \
             written raises it: {path} line {n}, {name}:\n{quoted}The cause is in that line or in \
             the code that leads to it, for the input of the test: change it there.\n"
        ))
    })
}
