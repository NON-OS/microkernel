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

//! A plan split in name only, every task proving the same sealed tests,
//! goes back to the planner with the reason; a plan whose tasks prove
//! different tests, or a single task, is taken.

use agent_forge::forge::plan;
use agent_forge::tree::Tree;

use crate::project::{config, PLAN, PROMPT, SEALED, TEST};
use crate::scratch::Scratch;
use crate::script::Script;

const SPLIT: &str =
    "task lexer the lexer\nwrites lexer src\nproves lexer tests/sealed/test_add.sh\n\
    task parser the parser\nwrites parser src\nproves parser tests/sealed/test_add.sh\n";

#[test]
fn a_plan_split_in_name_only_is_sent_back() {
    let s = Scratch::new("split");
    let seals = vec![(SEALED.to_string(), TEST.to_string())];
    let mut engine = Script::default().answer("planner", SPLIT).answer("planner", PLAN);
    let p = plan(&mut engine, s.path(), &config(false), "adder", PROMPT, &seals, &Tree::default())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(p.planned && p.graph.tasks.len() == 1, "the second, one-task plan is taken");
    let asked = engine.shown("planner");
    assert_eq!(asked.len(), 2);
    assert!(asked[1].contains("every task proves the same sealed tests"), "{}", asked[1]);
}

#[test]
fn tasks_that_prove_different_tests_are_a_plan() {
    let s = Scratch::new("split-ok");
    let seals = vec![
        (SEALED.to_string(), TEST.to_string()),
        ("tests/sealed/test_two.sh".to_string(), "true\n".to_string()),
    ];
    let two = "task add adds\nwrites add src\nproves add tests/sealed/test_add.sh\n\
        task two the second\nwrites two src\nproves two tests/sealed/test_two.sh\n";
    let mut engine = Script::default().answer("planner", two);
    let p = plan(&mut engine, s.path(), &config(false), "adder", PROMPT, &seals, &Tree::default())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(p.planned && p.graph.tasks.len() == 2);
    assert_eq!(engine.shown("planner").len(), 1);
}
