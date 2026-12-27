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
//! The address of an object Python prints is not told: it differs from one
//! run to the next, so a report holding one would make the same failure a
//! new question each time. Benchmark project 31-calc, once failed tests
//! were reported with their locals, told `parse_expression = <function
//! evaluate.<locals>.parse_expression at 0x7f7ab76ee520>`.

use agent_forge::check::quiet;

use super::build_tests::tested;

const HELD: &str = "def test_held():\n    def inner():\n        return 1\n    \
    box = object()\n    assert inner() == 2, box\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_failed_test_holding_objects_is_told_the_same_on_every_run() {
    let (a, _) = tested("test_held.py", HELD);
    let (b, _) = tested("test_held.py", HELD);
    assert!(!a.passed && a.output.contains(" at 0x"), "{}", a.output);
    assert_eq!(quiet(&a.output), quiet(&b.output));
    assert!(quiet(&a.output).contains("<object object at 0x?>"), "{}", a.output);
}

#[test]
fn only_an_address_closing_a_name_is_hidden() {
    for (said, told) in [
        ("f          = <function f at 0x7f7ab76ee520>", "f          = <function f at 0x?>"),
        ("x = [<A at 0xdead>, <B at 0xbeef1>]", "x = [<A at 0x?>, <B at 0x?>]"),
        ("E   jump at 0x7f7ab76ee520 failed", "E   jump at 0x7f7ab76ee520 failed"),
        ("E   <short at 0x1f2>", "E   <short at 0x1f2>"),
        ("E   ends at 0x", "E   ends at 0x"),
    ] {
        assert_eq!(quiet(said), format!("{told}\n"));
    }
}
