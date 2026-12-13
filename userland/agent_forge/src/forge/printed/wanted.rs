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
//! What the test wanted in place of a line the program printed itself.
//! When the assertion of the test quotes a string that the same line of
//! code could print, the line is right to run and only a value it fills
//! in is wrong: benchmark project 25-csv-sum, attempts five and six of a
//! later run, printed `error: row 4: bad value 'x7'` where the test
//! wanted row 2, and was told to find why the line ran.

use super::super::stderr::unquote;
use super::{closes, literals, prints};

/// The note for a line the program printed itself, said `at` a line of
/// `code`: a value it fills in is wrong when the test wanted another
/// string that line prints, and it should not have run otherwise.
pub(super) fn note(report: &str, code: &str, said: &str, at: &str, ran: &str) -> String {
    match wanted(report, code, said) {
        Some(want) => format!(
            "\nThe program {at}, where the test wanted `{want}`. That line is right to run; a \
             value it fills in is not. Find why that value differs from the one the test \
             wants.\n"
        ),
        None => format!(
            "\nThe program {at}. That line ran, so the arguments the test gave made it \
             run.{ran} Find why it ran for them, rather than change what it prints.\n"
        ),
    }
}

/// The string the first `assert '<want>' in` or `== ` line of `report`
/// quotes, when `code` holds a literal that prints it too and it is not
/// `said`.
fn wanted(report: &str, code: &str, said: &str) -> Option<String> {
    report.lines().find_map(|line| {
        let rest = line.trim_start_matches('E').trim().strip_prefix("assert ")?;
        let quote = rest.chars().next().filter(|c| *c == '\'' || *c == '"')?;
        let len = closes(&rest[1..], quote)?;
        let after = &rest[1 + len + 1..];
        (after.starts_with(" in ") || after.starts_with(" == ")).then_some(())?;
        let want = unquote(&rest[1..], quote);
        let printable = literals(code).iter().any(|l| prints(l, &want));
        (printable && want != said).then_some(want)
    })
}
