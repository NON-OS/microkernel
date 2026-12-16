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
//! A bool passed where a number is checked. bool is a subclass of int in
//! Python, so `isinstance(True, (int, float))` holds, and a check written
//! that way lets True through where the test wanted an error (benchmark
//! project 47-calc-rpc: `c.call("mul", True, 2)` did not raise, four of
//! its five tests passed, and the note quoted only the call). When the
//! call that did not raise passes True or False, each written line that
//! checks for int with isinstance and never names bool is named, under
//! one telling of why: five lines checked alike in a later run each
//! carried it whole.

use crate::tree::Change;

/// What `unraised` puts before the call that did not raise.
const QUOTED: &str = "The call that did not raise";

/// Each written Python line that checks for int and not for bool, when
/// the call that did not raise passes a bool; nothing otherwise.
pub fn boolean(changes: &[Change], report: &str) -> String {
    let Some(passed) = passes(report) else { return String::new() };
    let mut named = Vec::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py") && !c.path.starts_with("tests/")) {
        let Some(after) = c.after.as_deref() else { continue };
        let text = String::from_utf8_lossy(after);
        for (code, n) in text.lines().map(str::trim).zip(1..) {
            let checks = code.contains("isinstance(") && code.contains("int");
            if code.starts_with('#') || !checks || code.contains("bool") {
                continue;
            }
            named.push(format!("In {}, line {n}, `{code}` lets it through", c.path));
        }
    }
    if named.is_empty() {
        return String::new();
    }
    format!(
        "\nThe call that did not raise passes {passed}, and bool is a subclass of int in \
         Python, so isinstance({passed}, int) is True. {}. Reject a bool first: \
         isinstance(p, bool) or not isinstance(p, (int, float)).\n",
        named.join(".\n")
    )
}

/// True or False, when the quoted call that did not raise passes it as an
/// argument.
fn passes(report: &str) -> Option<&'static str> {
    let (_, block) = report.split_once(QUOTED)?;
    let block = block.split("\n\n").next()?;
    let words: Vec<&str> = block.split(['(', ')', ',', ' ', '\n']).collect();
    ["True", "False"].into_iter().find(|b| words.contains(b))
}
