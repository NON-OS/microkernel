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

//! A failed test that is not a shell script is told with the line of the
//! sealed test that raised the failure. A JavaScript report names it only
//! as a file, a line and a column inside a stack of frames, and a small
//! model reads past that; the line itself, quoted under the report, is
//! what its change must make true. A pytest report quotes the line
//! itself, so nothing is added for one.

const MOST: usize = 3;

/// The lines of the sealed tests the report names as `<path>:<line>`, each
/// once and three at most; nothing when it names none.
pub fn raised(sealed: &[(String, String)], report: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    // The place a test starts is not the place it failed.
    let frames = report.lines().filter(|l| !l.trim_start().starts_with("location:"));
    for line in frames {
        let tests = sealed.iter().filter(|(p, _)| !p.ends_with(".sh") && !p.ends_with(".py"));
        for (path, text) in tests {
            let Some(n) = number(line, path) else { continue };
            let Some(code) = text.lines().nth(n - 1).map(str::trim) else { continue };
            let told = format!("{path} line {n}: {code}");
            if !code.is_empty() && !out.contains(&told) && out.len() < MOST {
                out.push(told);
            }
        }
    }
    if out.is_empty() {
        return String::new();
    }
    format!("\nThe lines of the sealed test that failed:\n{}\n", out.join("\n"))
}

/// The line number that follows `<path>:` in a line of a report.
fn number(line: &str, path: &str) -> Option<usize> {
    let after = line.split_once(&format!("{path}:"))?.1;
    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok().filter(|n| *n > 0)
}
