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

//! Every shell reference of the benchmarks, each proved to pass its sealed
//! tests in a POSIX sh (`forge bench-check`), is told nothing: the check
//! speaks only of what a POSIX sh does not take.

use agent_forge::forge::bashisms;
use agent_forge::tree::Change;

const REFERENCES: [(&str, &str); 8] = [
    (
        "reverse.sh",
        include_str!("../../../../benchmarks/autonomy/reference/08-reverse-lines/src/reverse.sh"),
    ),
    (
        "vowels.sh",
        include_str!("../../../../benchmarks/autonomy/reference/09-count-vowels/src/vowels.sh"),
    ),
    (
        "number.sh",
        include_str!("../../../../benchmarks/held-out-sh/reference/01-number-lines/src/number.sh"),
    ),
    (
        "count.sh",
        include_str!("../../../../benchmarks/held-out-sh/reference/02-char-count/src/count.sh"),
    ),
    ("sum.sh", include_str!("../../../../benchmarks/held-out-sh/reference/03-sum-ints/src/sum.sh")),
    (
        "repeat.sh",
        include_str!("../../../../benchmarks/held-out-sh/reference/04-repeat-text/src/repeat.sh"),
    ),
    (
        "longest.sh",
        include_str!("../../../../benchmarks/held-out-sh/reference/05-longest-line/src/longest.sh"),
    ),
    (
        "join.sh",
        include_str!("../../../../benchmarks/held-out-sh/reference/06-join-args/src/join.sh"),
    ),
];

#[test]
fn a_reference_that_passes_in_a_posix_sh_is_told_nothing() {
    for (name, text) in REFERENCES {
        assert!(text.starts_with("#!/bin/sh"), "{name} is a shell script");
        let c = Change { path: format!("src/{name}"), before: None, after: Some(text.into()) };
        assert_eq!(bashisms(&[c]), "", "{name}");
    }
}

#[test]
fn the_sealed_shell_tests_are_posix_too() {
    let tests = [
        include_str!(
            "../../../../benchmarks/autonomy/08-reverse-lines/tests/sealed/test_reverse.sh"
        ),
        include_str!("../../../../benchmarks/autonomy/09-count-vowels/tests/sealed/test_vowels.sh"),
        include_str!(
            "../../../../benchmarks/held-out-sh/04-repeat-text/tests/sealed/test_repeat.sh"
        ),
        include_str!("../../../../benchmarks/held-out-sh/06-join-args/tests/sealed/test_join.sh"),
    ];
    for text in tests {
        let c = Change { path: "t.sh".into(), before: None, after: Some(text.into()) };
        assert_eq!(bashisms(&[c]), "");
    }
}
