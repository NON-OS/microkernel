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

//! A loop of tries that sleeps after every failed one, the last too. It
//! sleeps once more than it waits between tries, and a test that records
//! the sleeps gets one more than it wants (benchmark project
//! 49-health-retry, attempt six of a run: `for _ in range(retries + 1):`
//! slept after each failed probe, and the test wanted two sleeps of three
//! tries). Named when the report says the left side holds one more item,
//! for a `for ... in range(...)` loop whose block sleeps and never tests
//! its variable. The files of the coder are read as text, never run.

use crate::forge::closed::indent;
use crate::tree::Change;

/// What pytest says of a list that holds one more item than wanted.
const MORE: [&str; 2] = ["Left contains one more item", "Left contains 1 more item"];

/// Each written loop of tries that sleeps after its last try too, when the
/// report says the test got one more item than it wanted.
pub fn slept(changes: &[Change], report: &str) -> String {
    let mut out = String::new();
    if !MORE.iter().any(|m| report.contains(m)) {
        return out;
    }
    for c in changes.iter().filter(|c| c.path.ends_with(".py") && !c.path.starts_with("tests/")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let lines: Vec<&str> = text.lines().collect();
        for (k, line) in lines.iter().enumerate() {
            let Some(var) = ranged(line.trim()) else { continue };
            let depth = indent(line);
            let block: Vec<(usize, &str)> = (lines.iter().enumerate().skip(k + 1))
                .filter(|(_, l)| !l.trim().is_empty())
                .take_while(|(_, l)| indent(l) > depth)
                .map(|(m, l)| (m + 1, l.trim()))
                .collect();
            let tested = block.iter().any(|(_, l)| l.starts_with("if ") && names(l, var));
            let Some((m, sleep)) = block.iter().find(|(_, l)| l.contains("sleep(")) else {
                continue;
            };
            if tested {
                continue;
            }
            out.push_str(&format!(
                "\nIn {}, line {}, the loop `{}` sleeps at line {m}, `{sleep}`, after every \
                 failed try, the last one too, so it sleeps once more than it waits between \
                 tries, and the test got one more item than it wanted. Sleep only between \
                 tries: skip the sleep after the last one, as `for attempt in range(n):` with \
                 `if attempt < n - 1:` before the sleep.\n",
                c.path,
                k + 1,
                line.trim()
            ));
        }
    }
    out
}

/// The variable of a `for v in range(...):` line.
fn ranged(code: &str) -> Option<&str> {
    let (var, rest) = code.strip_prefix("for ")?.split_once(" in ")?;
    rest.starts_with("range(").then_some(var.trim())
}

/// Whether `code` names `var` as a whole word.
fn names(code: &str, var: &str) -> bool {
    code.split(|c: char| !(c.is_alphanumeric() || c == '_')).any(|w| w == var)
}
