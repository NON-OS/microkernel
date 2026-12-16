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

//! What a run of tests found.

use super::build::Build;
use super::ported::ported;
use super::quiet::quiet;
use super::warned::warned;

/// The result of one test file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub path: String,
    pub passed: bool,
    /// Whether the test ran at all: false when no runner takes the file or
    /// the box could not be started.
    pub ran: bool,
    pub output: String,
    /// How long it ran in the box, its build included; 0 for a file that
    /// was never run.
    pub ms: u32,
    /// The build before it ran, for a file that is built first.
    pub build: Option<Build>,
}

/// The counts a `tested` event carries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Score {
    pub sealed_passed: u16,
    pub sealed_failed: u16,
    pub added_passed: u16,
    pub added_failed: u16,
}

impl Score {
    pub fn of(sealed: &[Outcome], added: &[Outcome]) -> Score {
        let count = |o: &[Outcome], p: bool| o.iter().filter(|x| x.passed == p).count() as u16;
        Score {
            sealed_passed: count(sealed, true),
            sealed_failed: count(sealed, false),
            added_passed: count(added, true),
            added_failed: count(added, false),
        }
    }
}

/// The failures, as a model reads them: each failing file and the end of
/// what it printed.
pub fn failures(outcomes: &[Outcome]) -> String {
    outcomes
        .iter()
        .filter(|o| !o.passed)
        .map(|o| {
            format!("FAILED {}\n{}\n", o.path, tail(&warned(&ported(&quiet(&o.output))), 3000))
        })
        .collect()
}

fn tail(s: &str, n: usize) -> &str {
    let mut at = s.len().saturating_sub(n);
    while !s.is_char_boundary(at) {
        at += 1;
    }
    &s[at..]
}

/// The failure is the test never reaching the code: a name it never
/// imported, a module it named wrongly, a file its runner could not load, or
/// a file with no test in it at all.
pub fn unreached(output: &str) -> bool {
    [
        "NameError",
        "ImportError",
        "ModuleNotFoundError",
        "ERROR collecting",
        "ReferenceError",
        "no tests ran",
        "running 0 tests",
    ]
    .iter()
    .any(|m| output.contains(m))
}

/// A failure of the file of the tester at `path` that is evidence about the code:
/// for Python and JavaScript, an assertion that ran against it and failed;
/// for Rust, a test that panicked; for a shell or C test, which have no
/// such mark, any failure that reached it.
pub fn evidence(path: &str, output: &str) -> bool {
    if unreached(output) {
        return false;
    }
    match path.rsplit_once('.').map(|(_, e)| e) {
        Some("py") => output.contains("AssertionError") || output.contains("\nE       assert "),
        Some("js" | "mjs") => output.contains("AssertionError"),
        Some("rs") => output.contains("panicked at"),
        _ => true,
    }
}
