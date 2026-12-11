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
//! What ends a task: its attempts, its tokens, the loop guard.

use agent_graph::event::{Event, Spent, Why};
use agent_graph::replay::Status;
use agent_graph::state::State;
use agent_graph::Unit;

use crate::fixture::{graph, tree, CORE};
use crate::steps::{approved, begin, exhausted, offer, ok};

const NOT_YET: Result<(), &str> = Err("a task is exhausted only by what it has run out of");

#[test]
fn attempts_run_out() {
    let g = graph();
    let mut p = approved(&g);
    for n in 1..=3 {
        begin(&mut p, n);
        assert_eq!(
            offer(&mut p, CORE, n, exhausted(Unit::Attempts)),
            if n < 3 { NOT_YET } else { Ok(()) }
        );
        if n < 3 {
            ok(&mut p, CORE, n, Event::Rewound { tree: tree(1), why: Why::Stuck });
        }
    }
    assert_eq!(p.runs[usize::from(CORE)].state, State::Exhausted);
}

#[test]
fn no_attempt_starts_past_the_limit() {
    let g = graph();
    let mut p = approved(&g);
    for n in 1..=3 {
        begin(&mut p, n);
        ok(&mut p, CORE, n, Event::Rewound { tree: tree(1), why: Why::Stuck });
    }
    ok(&mut p, CORE, 0, Event::Ready);
    let box_hash = p.boxes[usize::from(CORE)];
    let attempt = Event::Attempt { base: tree(1), box_hash };
    assert_eq!(offer(&mut p, CORE, 4, attempt), Err("the task has no attempts left"));
}

#[test]
fn tokens_past_the_limit_end_the_task() {
    let g = graph();
    let mut p = approved(&g);
    begin(&mut p, 1);
    assert_eq!(offer(&mut p, CORE, 1, exhausted(Unit::Tokens)), NOT_YET);
    ok(&mut p, CORE, 1, Event::Used { tokens: 200_001, wall_ms: 0 });
    let t = Event::Tested {
        tree: tree(2),
        sealed_passed: 1,
        sealed_failed: 0,
        added_passed: 0,
        added_failed: 0,
    };
    assert_eq!(
        offer(&mut p, CORE, 1, t),
        Err("the task is over its limit; it can only end exhausted")
    );
    ok(&mut p, CORE, 1, exhausted(Unit::Tokens));
    assert_eq!(p.status(), Status::Stopped);
}

#[test]
fn the_loop_guard_ends_a_task_on_its_second_repeat() {
    let g = graph();
    let mut p = approved(&g);
    begin(&mut p, 1);
    ok(&mut p, CORE, 1, Event::Repeat { diff: [5; 32] });
    let loop_end = Event::Exhausted { spent: Spent::Loop };
    assert_eq!(offer(&mut p, CORE, 1, loop_end.clone()), NOT_YET);
    ok(&mut p, CORE, 1, Event::Rewound { tree: tree(1), why: Why::Stuck });
    begin(&mut p, 2);
    ok(&mut p, CORE, 2, Event::Repeat { diff: [5; 32] });
    ok(&mut p, CORE, 2, loop_end);
}
