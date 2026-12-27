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
//! A change whose sealed tests pass and that the reviewer rejects is
//! reviewed again by the larger model `coder_up` names, shown the first
//! reason; its verdict stands. Without one, the first rejection stands.

use agent_forge::agents::{blames, SECOND, WHICH};

use crate::project::{config, run, GOOD, PLAN};
use crate::script::Script;

/// The adder written right twice, in two spellings, so the second is no repeat.
const AGAIN: &str = "FILE: src/add.sh\n```\necho $(( $1 + $2 ))\n```\n";
const WRONG: &str = "it should subtract\nVERDICT: REJECT";

fn engine(up: &[&str]) -> Script {
    let s = Script::default().answer("planner", PLAN).answer("coder", GOOD).answer("coder", AGAIN);
    up.iter().fold(s.answer("reviewer", WRONG), |s, a| s.answer("coder-up", a))
}

fn models(engine: &Script) -> Vec<&str> {
    engine.asked.iter().map(|(m, _)| m.as_str()).filter(|m| *m != "planner").collect()
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_rejected_green_change_is_reviewed_again_by_the_larger_model() {
    let mut cfg = config(false);
    cfg.coder_up = Some("coder-up".into());
    let mut engine = engine(&["it adds as the project asks\nVERDICT: APPROVE"]);
    let (outcome, _dir) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped, "the second verdict stands");
    assert_eq!(models(&engine), ["coder", "reviewer", "coder-up"]);
    let second = engine.shown("coder-up").concat();
    assert!(second.contains(SECOND) && second.contains("it should subtract"), "{second}");
    assert!(!second.contains(WHICH), "no tester failed, so the project is judged again");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_rejection_the_larger_model_makes_too_is_told_to_the_next_attempt() {
    let mut cfg = config(false);
    cfg.coder_up = Some("coder-up".into());
    let mut engine = engine(&["it hard-codes 5\nVERDICT: REJECT", "it adds\nVERDICT: APPROVE"]);
    let (outcome, _dir) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(models(&engine), ["coder", "reviewer", "coder-up", "coder", "reviewer", "coder-up"]);
    let told = &engine.shown("coder")[1];
    assert!(told.contains("The reviewer rejected it: it hard-codes 5"), "{told}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn without_a_larger_model_the_first_rejection_stands() {
    let mut engine = engine(&[]).answer("reviewer", "it adds\nVERDICT: APPROVE");
    let (outcome, _dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(models(&engine), ["coder", "reviewer", "coder", "reviewer"]);
    assert!(engine.shown("coder")[1].contains("The reviewer rejected it: it should subtract"));
}

/// A test of a tester that wants 1 plus 1 to be 3.
const WRONG_TEST: &str = "FILE: test_extra.sh\n```\n[ \"$(sh src/add.sh 1 1)\" = 3 ]\n```\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_change_failed_only_by_a_tester_is_judged_by_which_side_is_wrong() {
    let mut cfg = config(true);
    cfg.coder_up = Some("coder-up".into());
    let mut engine = Script::default()
        .answer("planner", PLAN)
        .answer("coder", GOOD)
        .answer("tester", WRONG_TEST)
        .answer("reviewer", "the test assumes 1 plus 1 is 3\nVERDICT: REJECT")
        .answer("coder-up", "1 plus 1 is 2, and the test wants 3\nWRONG: TEST");
    let (outcome, _dir) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped, "a test named wrong approves");
    let second = engine.shown("coder-up").concat();
    assert!(second.contains(SECOND) && second.contains(WHICH), "{second}");
    assert!(second.contains("the test assumes 1 plus 1 is 3"), "{second}");
}

#[test]
fn only_a_last_line_naming_the_test_or_the_change_is_a_judgement() {
    assert_eq!(blames("it wants 3\nWRONG: TEST"), Some(true));
    assert_eq!(blames("it adds\n**wrong: change**\n"), Some(false));
    assert_eq!(blames("WRONG: CHANGE\nthen again\nWRONG: TEST"), Some(true));
    assert_eq!(blames("WRONG: TEST\nWRONG: BOTH"), Some(true), "a line naming neither is passed");
    assert_eq!(blames("the test is wrong\nVERDICT: APPROVE"), None);
}
