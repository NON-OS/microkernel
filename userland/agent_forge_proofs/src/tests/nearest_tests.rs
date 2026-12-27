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

//! A task goes on from its nearest failed attempt: when an attempt fails
//! more tests than an earlier one did, the next attempt is told of the
//! earlier one, and of the last one when it is the nearest so far.

use agent_graph::Unit;

use crate::project::{config, run, script, GOOD};

/// Fails the sealed test and names one failed check.
const NEAR: &str = "FILE: src/add.sh\n```\necho 'FAIL - one' >&2\necho near\n```\n";
/// Fails the sealed test and names three failed checks.
const FAR: &str = "FILE: src/add.sh\n```\nfor c in a b c; do echo \"FAIL - $c\" >&2; done\n\
                   echo far\n```\n";
const ASIDE: &str = "so the last one is put aside";

/// What the coder was told in attempt `at` + 1 of a run that ships.
fn told(coder: &[&str], at: usize) -> String {
    let mut engine = script(coder);
    let mut cfg = config(false);
    cfg.limit.set(Unit::Attempts, 4);
    let (outcome, _s) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    engine.shown("coder")[at].clone()
}

fn third(coder: &[&str]) -> String {
    told(coder, 2)
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_attempt_further_off_is_put_aside_for_the_nearest() {
    let told = third(&[NEAR, FAR, GOOD]);
    assert!(told.contains(ASIDE), "{told}");
    assert!(told.contains("echo near") && !told.contains("echo far"), "{told}");
    assert_eq!(told.matches("The tests failed:").count(), 1, "{told}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_attempt_nearer_than_any_before_is_the_one_told() {
    let told = third(&[FAR, NEAR, GOOD]);
    assert!(!told.contains(ASIDE), "{told}");
    assert!(told.contains("echo near") && !told.contains("echo far"), "{told}");
}

fn fourth(coder: &[&str]) -> String {
    told(coder, 3)
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_nearest_stays_through_two_attempts_further_off() {
    let told = fourth(&[NEAR, FAR, FAR.replace("a b c", "a b").as_str(), GOOD]);
    assert_eq!(told.matches(ASIDE).count(), 1, "{told}");
    assert!(told.contains("echo near") && !told.contains("echo far"), "{told}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_nearer_attempt_takes_the_place_of_the_first() {
    let told = fourth(&[FAR, NEAR, FAR.replace("a b c", "a b").as_str(), GOOD]);
    assert!(told.contains(ASIDE), "{told}");
    assert!(told.contains("echo near") && !told.contains("echo far"), "{told}");
}

/// Does not parse: sh stops at the unclosed `if` before running a line.
const BROKEN: &str = "FILE: src/add.sh\n```\nif true; then\necho broken\n```\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_attempt_that_does_not_parse_is_never_the_nearest() {
    let told = fourth(&[FAR, BROKEN, FAR.replace("a b c", "a b").as_str(), GOOD]);
    assert!(!told.contains("echo broken"), "{told}");
    assert!(told.contains("for c in a b;") && !told.contains(ASIDE), "{told}");
    let next = third(&[FAR, BROKEN, GOOD]);
    assert!(next.contains("does not parse") && next.contains("echo broken"), "{next}");
}

/// Fails the sealed test as a test that never reached the code: its runner
/// says the module would not import, and names no failed check.
const UNREACHED: &str = "FILE: src/add.sh\n```\necho 'ImportError: no add' >&2\nexit 1\n```\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_attempt_whose_tests_never_reached_its_code_is_never_the_nearest() {
    // A tier-4 run on the 16 GB class went back five times to an attempt
    // whose module would not import, putting aside one that ran its tests.
    let told = third(&[UNREACHED, NEAR, GOOD]);
    assert!(!told.contains(ASIDE), "{told}");
    assert!(told.contains("echo near") && !told.contains("no add"), "{told}");
}

/// Fails the sealed test as a test whose setup failed: pytest names it on
/// an ERROR line, not a FAILED one.
const ERRED: &str =
    "FILE: src/add.sh\n```\necho 'ERROR test_add - AttributeError: x' >&2\nexit 1\n```\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_test_whose_setup_failed_counts_as_failed() {
    let told = third(&[ERRED, NEAR, GOOD]);
    assert!(!told.contains(ASIDE), "{told}");
    assert!(told.contains("echo near"), "{told}");
}

/// Fails the sealed test as a test that ran out of time, or one whose
/// teardown hung: the tests after it never ran, and no check is named.
#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_attempt_that_hung_is_never_the_nearest() {
    for said in ["[the test ran out of time]", "The teardown of t ran past 20 seconds:"] {
        let hung = format!("FILE: src/add.sh\n```\necho '{said}' >&2\nexit 1\n```\n");
        let told = third(&[&hung, NEAR, GOOD]);
        assert!(!told.contains(ASIDE) && told.contains("echo near"), "{told}");
    }
}
