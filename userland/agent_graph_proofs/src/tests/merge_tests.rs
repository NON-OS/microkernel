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
//! No red change, and no change a reviewer did not approve, ever merges.

use agent_graph::event::{Event, Verdict, Why};
use agent_graph::state::State;

use crate::fixture::{graph, tree, CORE};
use crate::steps::{approved, begin, offer, ok};

fn tested(red: bool) -> Event {
    let sealed_failed = u16::from(red);
    Event::Tested {
        tree: tree(2),
        sealed_passed: 1,
        sealed_failed,
        added_passed: 1,
        added_failed: 0,
    }
}

const NOT_MERGED: Result<(), &str> = Err("only the tested tree a reviewer approved merges");

#[test]
fn a_red_change_never_merges() {
    let g = graph();
    let mut p = approved(&g);
    begin(&mut p, 1);
    ok(&mut p, CORE, 1, tested(true));
    let approve = Event::Reviewed { diff: [1; 32], verdict: Verdict::Approve };
    assert_eq!(offer(&mut p, CORE, 1, approve), Err("only a green change is reviewed"));
    assert_eq!(offer(&mut p, CORE, 1, Event::Merged { tree: tree(2) }), NOT_MERGED);
    let rewind = Err("a rewind names its cause and puts back the attempt's base");
    assert_eq!(offer(&mut p, CORE, 1, Event::Rewound { tree: tree(2), why: Why::Red }), rewind);
    assert_eq!(
        offer(&mut p, CORE, 1, Event::Rewound { tree: tree(1), why: Why::Rejected }),
        rewind
    );
    ok(&mut p, CORE, 1, Event::Rewound { tree: tree(1), why: Why::Red });
    assert_eq!(p.runs[usize::from(CORE)].state, State::Rewound);
}

#[test]
fn only_an_approved_tested_tree_merges() {
    let g = graph();
    let mut p = approved(&g);
    begin(&mut p, 1);
    ok(&mut p, CORE, 1, tested(false));
    ok(&mut p, CORE, 1, Event::Reviewed { diff: [1; 32], verdict: Verdict::Reject });
    assert_eq!(offer(&mut p, CORE, 1, Event::Merged { tree: tree(2) }), NOT_MERGED);
    ok(&mut p, CORE, 1, Event::Rewound { tree: tree(1), why: Why::Rejected });
    begin(&mut p, 2);
    ok(&mut p, CORE, 2, tested(false));
    ok(&mut p, CORE, 2, Event::Reviewed { diff: [2; 32], verdict: Verdict::Approve });
    assert_eq!(offer(&mut p, CORE, 2, Event::Merged { tree: tree(9) }), NOT_MERGED);
    ok(&mut p, CORE, 2, Event::Merged { tree: tree(2) });
    assert_eq!(p.green, Some(tree(2)));
}

/// Every sealed test passed and the test of a tester failed.
fn tester_red() -> Event {
    Event::Tested {
        tree: tree(2),
        sealed_passed: 1,
        sealed_failed: 0,
        added_passed: 0,
        added_failed: 1,
    }
}

#[test]
fn a_testers_failing_test_does_not_stop_a_green_change_merging() {
    let g = graph();
    let mut p = approved(&g);
    begin(&mut p, 1);
    ok(&mut p, CORE, 1, tester_red());
    ok(&mut p, CORE, 1, Event::Reviewed { diff: [1; 32], verdict: Verdict::Approve });
    ok(&mut p, CORE, 1, Event::Merged { tree: tree(2) });
    assert_eq!(p.runs[usize::from(CORE)].state, State::Merged);
}

#[test]
fn a_log_that_rewound_on_a_testers_failure_still_replays() {
    let g = graph();
    let mut p = approved(&g);
    begin(&mut p, 1);
    ok(&mut p, CORE, 1, tester_red());
    ok(&mut p, CORE, 1, Event::Rewound { tree: tree(1), why: Why::Red });
    assert_eq!(p.runs[usize::from(CORE)].state, State::Rewound);
}
