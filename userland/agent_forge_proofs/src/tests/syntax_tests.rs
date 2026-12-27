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

//! A red attempt whose script does not parse is told so ahead of its test
//! report, in the words of the shell that read it, and one written in bash
//! is told the POSIX way; a script that parses and is POSIX hears neither.

use crate::project::{config, run, script, BAD, GOOD};

/// No `fi`: no shell reads it.
const BROKEN: &str = "FILE: src/add.sh\n```\nif [ $# -eq 2 ]; then\n  echo $(($1 + $2))\n```\n";
/// Bash: the sum by an arithmetic command.
const BASH: &str = "FILE: src/add.sh\n```\n(( sum = $1 + $2 ))\necho $sum\n```\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_script_that_does_not_parse_is_said_before_the_tests() {
    let mut engine = script(&[BROKEN, GOOD]);
    let (outcome, _dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let second = &engine.shown("coder")[1];
    let said = second.find("src/add.sh does not parse, so no test could run it:");
    let tests = second.find("The tests failed:");
    assert!(said.is_some() && said < tests, "{second}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_script_in_bash_is_told_the_posix_way() {
    let mut engine = script(&[BASH, GOOD]);
    let (outcome, _dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let second = &engine.shown("coder")[1];
    assert!(second.contains("src/add.sh is run by a strict POSIX sh"), "{second}");
    assert!(second.contains("- line 1: `(( ))` and `for ((...))` are bash"), "{second}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_wrong_script_that_parses_hears_neither() {
    let mut engine = script(&[BAD, GOOD]);
    let (outcome, _dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let second = &engine.shown("coder")[1];
    assert!(second.contains("The tests failed:"), "{second}");
    assert!(!second.contains("does not parse") && !second.contains("POSIX sh, which"), "{second}");
}
