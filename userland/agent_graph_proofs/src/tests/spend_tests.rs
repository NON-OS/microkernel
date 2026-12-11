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
//! A spend past the NOX limit of the task is never granted; a dependency that
//! ends blocks; a project ships only whole.

use agent_graph::event::{Event, Verdict};
use agent_graph::{Unit, PROJECT};

use crate::fixture::{graph, tree, CLI, CORE};
use crate::steps::{approved, begin, exhausted, offer, ok};

#[test]
fn a_spend_past_the_nox_limit_is_never_granted() {
    let g = graph();
    let mut p = approved(&g);
    begin(&mut p, 1);
    let spend = |amount, granted| Event::Spend { amount, recipient: [8; 32], granted };
    ok(&mut p, CORE, 1, spend(30, true));
    assert_eq!(
        offer(&mut p, CORE, 1, spend(11, true)),
        Err("a granted spend is over the task's nox limit")
    );
    ok(&mut p, CORE, 1, spend(11, false));
    ok(&mut p, CORE, 1, spend(10, true));
    assert_eq!(p.runs[usize::from(CORE)].used.get(Unit::Nox), 40);
}

#[test]
fn a_dependency_that_ends_blocks_and_a_project_ships_whole() {
    let g = graph();
    let mut p = approved(&g);
    let unblocked = Err("a task is blocked only by a dependency that ended without merging");
    assert_eq!(offer(&mut p, CLI, 0, Event::Blocked { dep: CORE }), unblocked);
    let ship = Event::Shipped { tree: tree(1), package: [1; 32] };
    let whole = Err("a project ships only its green tree, once every task merged");
    assert_eq!(offer(&mut p, PROJECT, 0, ship.clone()), whole);
    begin(&mut p, 1);
    ok(&mut p, CORE, 1, Event::Used { tokens: 0, wall_ms: 600_001 });
    ok(&mut p, CORE, 1, exhausted(Unit::Wall));
    assert_eq!(offer(&mut p, CLI, 0, Event::Blocked { dep: 7 }), unblocked);
    ok(&mut p, CLI, 0, Event::Blocked { dep: CORE });
    let stopped = Err("the project event is not the next one its state allows");
    assert_eq!(offer(&mut p, PROJECT, 0, ship), stopped);
    let review = Event::Reviewed { diff: [0; 32], verdict: Verdict::Approve };
    assert_eq!(offer(&mut p, 9, 0, review), Err("the record names a task the graph does not have"));
}
