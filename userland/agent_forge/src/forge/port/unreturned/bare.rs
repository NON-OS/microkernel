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
//! A function a test unpacks that ends with no return: `port, stop =
//! start_server(0)` fails with "cannot unpack non-iterable NoneType
//! object", which names the test line and not the function that gave
//! None (benchmark project 48-notes-api: its start_server built a server
//! object and lost the line that returned what start of that object gave,
//! and two attempts in a row made the same change). When a test line that
//! unpacks a call fails so, each written definition of that function with
//! no return in its body is named.

use crate::tree::Change;

/// The error of unpacking what a function with no return gave.
const UNPACKED: &str = "cannot unpack non-iterable NoneType object";

/// Each written Python definition of the function a failed test line
/// unpacked None from, when its body has no return; nothing otherwise.
pub fn bare(changes: &[Change], report: &str) -> String {
    let mut out = String::new();
    let Some((line, name, _)) = unpacked(report, UNPACKED) else { return out };
    let head = format!("def {name}(");
    for c in changes.iter().filter(|c| c.path.ends_with(".py") && !c.path.starts_with("tests/")) {
        let Some(after) = c.after.as_deref() else { continue };
        let text = String::from_utf8_lossy(after);
        let lines: Vec<&str> = text.lines().collect();
        for (at, def) in lines.iter().enumerate().filter(|(_, l)| l.trim().starts_with(&head)) {
            let depth = def.len() - def.trim_start().len();
            let body = lines[at + 1..].iter().filter(|l| !l.trim().is_empty());
            let mut body = body.take_while(|l| l.len() - l.trim_start().len() > depth);
            if body.any(|l| l.trim().starts_with("return")) {
                continue;
            }
            out.push_str(&format!(
                "\nIn {}, line {}, {name} ends with no return, so it gives None, and the test \
                 unpacks what it gives: `{line}`. End {name} with a return of the values the \
                 test unpacks.\n",
                c.path,
                at + 1
            ));
        }
    }
    out
}

/// The failed test line above the first line with `mark`, the name of the
/// function it called, and the line with `mark`: the `>` line pytest marks
/// above the error.
pub(super) fn unpacked<'a>(report: &'a str, mark: &str) -> Option<(&'a str, &'a str, &'a str)> {
    let lines: Vec<&str> = report.lines().collect();
    let at = lines.iter().position(|l| l.contains(mark))?;
    let line = lines[..at].iter().rev().find(|l| l.starts_with('>'))?[1..].trim();
    let (_, call) = line.split_once('=')?;
    let name = call.trim().split('(').next()?.rsplit('.').next()?;
    Some((line, name, lines[at]))
}
