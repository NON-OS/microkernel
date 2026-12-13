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
//! The work as the agent loop reports it (abi/event_log_agents.md): the
//! The steps, the sentence and the written files of the view of agents at
//! work, on the turns a run can take: a test fails, the reviewer turns the
//! change down, a file is still arriving.

use nonos_city::world::caption;
use nonos_city::world::steps::{steps, Step};
use nonos_city::world::work::{Case, Crew, Goal, Work};
use nonos_city::world::written::files;

fn crew(role: u8, said: &str) -> Crew {
    Crew { role, said: said.into(), ..Crew::default() }
}

fn case(sealed: bool, result: u8) -> Case {
    Case { task: 0, sealed, result, duration_ms: 5, name: "tests/t.py".into() }
}

fn run() -> Work {
    let mut w = Work { goal: Some(Goal::default()), ..Work::default() };
    for (id, role) in [(0u16, 0u8), (1, 1), (2, 2), (3, 3)] {
        w.crew.insert(id, crew(role, ""));
    }
    w.crew.insert(1, crew(1, "FILE: src/a.py\n```\nx = 1\n```\n"));
    w
}

#[test]
fn a_failed_test_fails_the_test_step_and_says_the_coder_tries_again() {
    let mut w = run();
    w.cases = vec![case(true, 0), case(false, 1)];
    assert_eq!(steps(&w)[2], Step::Failed);
    assert_eq!(steps(&w)[3], Step::Waiting, "no step is lit after a failure");
    assert_eq!(caption(&w), "1 of 2 tests failed, so the coder tries again");
}

#[test]
fn a_review_turned_down_says_why() {
    let mut w = run();
    w.cases = vec![case(true, 1), case(false, 1)];
    w.crew.get_mut(&3).unwrap().review = Some((1, "it hard-codes the answers".into()));
    assert_eq!(steps(&w), [Step::Done, Step::Done, Step::Done, Step::Failed, Step::Waiting]);
    assert_eq!(caption(&w), "The reviewer turned the change down: it hard-codes the answers");
}

#[test]
fn the_tests_stay_open_until_the_tests_the_tester_added_ran() {
    let mut w = run();
    w.cases = vec![case(true, 1)];
    assert_eq!(steps(&w)[2], Step::Now);
    w.cases.push(case(false, 1));
    assert_eq!(steps(&w)[2], Step::Done);
    assert_eq!(caption(&w), "All 2 tests passed. The reviewer is reading the change");
}

#[test]
fn a_coder_still_answering_holds_the_write_step() {
    let mut w = run();
    w.crew.get_mut(&1).unwrap().speaking = true;
    assert_eq!(steps(&w)[1], Step::Now);
    assert_eq!(caption(&w), "The coder is thinking about how to write the code");
}

#[test]
fn a_file_still_arriving_is_shown_as_far_as_it_came() {
    let said =
        "Here it is.\nFILE: src/a.py\n```\ndef f():\n    return 1\n```\nFILE: src/b.py\n```\nx = ";
    let got = files(said);
    assert_eq!(got.len(), 2);
    assert_eq!((got[0].path, got[0].whole, got[0].lines.len()), ("src/a.py", true, 2));
    assert_eq!(
        (got[1].path, got[1].whole, got[1].lines.clone()),
        ("src/b.py", false, vec!["x = "])
    );
    assert!(files("FILE: src/c.py\nno fence here").is_empty(), "a path with no fence is no file");
}
