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
//! A test that got a string the code writes itself. When a pytest equality
//! fails on a string the written code holds as a literal, the model reads
//! the message as wrong and mends it, where the cause is the condition the
//! line sits under, which held. Benchmark project 44-line-server, attempt
//! six of a later run, answered "ECHO " with ERR unknown command under
//! `if not response:`, and was told only the failed assertion. Each line
//! that writes the string is named with the condition above it. The files
//! of the coder are read as text, never run.

use super::super::closed::indent;
use crate::tree::Change;

/// The fewest characters a string must have to be looked for in the code.
const LEAST: usize = 8;

/// Each written Python line that holds the string a failed equality got,
/// with the condition it sits under, as sentences for the next attempt.
pub fn answered(changes: &[Change], report: &str) -> String {
    let Some((got, want)) = report.lines().find_map(compared) else { return String::new() };
    let quoted = [format!("'{got}'"), format!("\"{got}\"")];
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(after) = c.after.as_deref() else { continue };
        let text = String::from_utf8_lossy(after);
        let lines: Vec<&str> = text.lines().collect();
        for (k, line) in lines.iter().enumerate() {
            let code = line.trim();
            if code.starts_with('#') || !quoted.iter().any(|q| code.contains(q.as_str())) {
                continue;
            }
            let opens =
                |l: &&&str| ["if ", "elif ", "else:"].iter().any(|w| l.trim().starts_with(w));
            let above = lines[..k].iter().rev().filter(|l| indent(l) < indent(line)).find(opens);
            let under = above.map_or(String::new(), |u| {
                format!("; it sits under `{}`, so that condition held for this input", u.trim())
            });
            out.push_str(&format!(
                "\nIn {}, line {}, `{code}` gives '{got}', what the test got where it wanted \
                 '{want}'{under}. Find why the code reached this line; the message is not \
                 the cause.\n",
                c.path,
                k + 1
            ));
        }
    }
    out
}

/// The string a failed pytest equality got and the one it wanted.
fn compared(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix('E')?.trim_start();
    let rest = rest.strip_prefix("AssertionError: ").unwrap_or(rest).strip_prefix("assert '")?;
    let (got, want) = rest.split_once("' == '")?;
    let want = want.strip_suffix('\'')?;
    (got.chars().count() >= LEAST).then_some((got, want))
}
