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

use agent_forge::agents::SECOND;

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
}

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

#[test]
fn without_a_larger_model_the_first_rejection_stands() {
    let mut engine = engine(&[]).answer("reviewer", "it adds\nVERDICT: APPROVE");
    let (outcome, _dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(models(&engine), ["coder", "reviewer", "coder", "reviewer"]);
    assert!(engine.shown("coder")[1].contains("The reviewer rejected it: it should subtract"));
}
