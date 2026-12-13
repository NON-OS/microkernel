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

//! What an attempt wrote, shown to the next beside its failure, and the
//! same failure without it. A small model shown the code that failed tends
//! to copy it back token for token, even sampled warm (the 7B coder wrote
//! one rle.py four times over on bench project 04); so once an attempt has
//! repeated a failed change, the next is shown what failed and not the code.

use crate::tree::Change;

pub(super) const HEAD: &str = "It wrote:\n";

/// What an attempt wrote, for the next attempt to read beside its failure.
pub fn written(changes: &[Change]) -> String {
    let mut out = String::from(HEAD);
    for c in changes {
        match &c.after {
            Some(b) => {
                out.push_str(&format!("FILE: {}\n```\n{}```\n", c.path, String::from_utf8_lossy(b)))
            }
            None => out.push_str(&format!("(removed {})\n", c.path)),
        }
    }
    out
}

/// `told` without the files `written` put in it: every FILE block and
/// removal after its head, up to the first line that is neither.
pub fn without_written(told: &str) -> String {
    let Some(at) = told.find(HEAD) else { return told.to_string() };
    let mut lines = told[at + HEAD.len()..].split_inclusive('\n').peekable();
    while let Some(l) = lines.peek() {
        if l.starts_with("(removed ") {
            lines.next();
        } else if l.starts_with("FILE: ") {
            lines.next();
            if lines.next_if(|f| f.trim_end() == "```").is_some() {
                for f in lines.by_ref() {
                    if f.trim_end() == "```" {
                        break;
                    }
                }
            }
        } else {
            break;
        }
    }
    format!("{}{}", &told[..at], lines.collect::<String>())
}
