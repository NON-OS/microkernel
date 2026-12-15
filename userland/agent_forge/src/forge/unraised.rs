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

//! The call a pytest `raises` block expected an error of. When the error
//! is not raised, pytest reports the line of the `with` and not the call
//! inside it, so the coder is not told which input should have raised:
//! a tier-2 run on the 16 GB class spent four attempts on such a report.
//! The block is quoted from the sealed test, with the asserts right after
//! it, which say what the error must hold.

mod boolean;
mod other;

pub use boolean::boolean;
pub use other::other;

const NOT_RAISED: &str = "DID NOT RAISE";
const MOST: usize = 3;
const AFTER: usize = 2;

/// The `with` blocks of the sealed Python tests that `report` names as
/// failed without the error raised; nothing when it names none.
pub fn unraised(sealed: &[(String, String)], report: &str) -> String {
    if !report.contains(NOT_RAISED) {
        return String::new();
    }
    let mut out: Vec<String> = Vec::new();
    for line in report.lines().map(str::trim) {
        for (path, text) in sealed.iter().filter(|(p, _)| p.ends_with(".py")) {
            let Some(n) = line.strip_prefix(path.as_str()).and_then(|r| r.strip_prefix(':')) else {
                continue;
            };
            let Some(n) = n.split(':').next().and_then(|n| n.parse::<usize>().ok()) else {
                continue;
            };
            let Some(told) = block(text, n).map(|b| format!("{path} line {n}:\n{b}")) else {
                continue;
            };
            if !out.contains(&told) && out.len() < MOST {
                out.push(told);
            }
        }
    }
    match out.is_empty() {
        true => String::new(),
        false => format!(
            "\nThe call that did not raise, as the sealed test makes it:\n{}\n",
            out.join("\n")
        ),
    }
}

/// The `with` at line `n` of `test`, the lines indented under it, and the
/// asserts right after it.
fn block(test: &str, n: usize) -> Option<String> {
    let lines: Vec<&str> = test.lines().collect();
    let head = *lines.get(n.checked_sub(1)?)?;
    if !head.trim_start().starts_with("with ") {
        return None;
    }
    let indent = |l: &str| l.len() - l.trim_start().len();
    let rest = &lines[n..];
    let inside =
        rest.iter().take_while(|l| indent(l) > indent(head) && !l.trim().is_empty()).count();
    let after =
        rest[inside..].iter().take(AFTER).take_while(|l| l.trim_start().starts_with("assert "));
    let all = [head].into_iter().chain(rest[..inside].iter().copied()).chain(after.copied());
    Some(all.map(|l| format!("{l}\n")).collect())
}
