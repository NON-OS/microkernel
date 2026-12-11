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
//! Nothing runs before the sealed tests are approved, and an attempt
//! is the next one, from the green tree, in the box of the task.

use agent_graph::event::{Event, Why};
use agent_graph::replay::Project;
use agent_graph::PROJECT;

use crate::fixture::{graph, tree, CLI, CORE};
use crate::steps::{approved, begin, offer, ok};

#[test]
fn nothing_runs_before_the_owner_approves() {
    let g = graph();
    let mut p = Project::new(&g).unwrap_or_else(|why| panic!("{why}"));
    let before = Err("no task moves before the sealed tests are approved");
    assert_eq!(offer(&mut p, CORE, 0, Event::Ready), before);
    let root = p.seal_root;
    let approve = Event::Approved { root, key: [1; 32] };
    let not_next = Err("the project event is not the next one its state allows");
    assert_eq!(offer(&mut p, PROJECT, 0, approve.clone()), not_next);
    let wrong_root = Err("the sealed root is not the graph's");
    assert_eq!(offer(&mut p, PROJECT, 0, Event::Sealed { root: [0; 32] }), wrong_root);
    ok(&mut p, PROJECT, 0, Event::Sealed { root });
    assert_eq!(offer(&mut p, CORE, 0, Event::Ready), before);
    let other = Event::Approved { root: [0; 32], key: [1; 32] };
    assert_eq!(offer(&mut p, PROJECT, 0, other), Err("the approved root is not the graph's"));
    let misfiled = Err("the record's task does not fit its kind");
    assert_eq!(offer(&mut p, CORE, 0, Event::Sealed { root }), misfiled);
    ok(&mut p, PROJECT, 0, approve);
    ok(&mut p, CORE, 0, Event::Ready);
}

#[test]
fn an_attempt_is_the_next_from_green_in_its_own_box() {
    let g = graph();
    let mut p = approved(&g);
    begin(&mut p, 1);
    ok(&mut p, CORE, 1, Event::Rewound { tree: tree(1), why: Why::Outside });
    ok(&mut p, CORE, 0, Event::Ready);
    let core_box = p.boxes[usize::from(CORE)];
    let cli_box = p.boxes[usize::from(CLI)];
    let next = Err("an attempt is the next one, in the task's own box");
    assert_eq!(offer(&mut p, CORE, 3, Event::Attempt { base: tree(1), box_hash: core_box }), next);
    assert_eq!(offer(&mut p, CORE, 2, Event::Attempt { base: tree(1), box_hash: cli_box }), next);
    let green = Err("an attempt starts from the project's green tree");
    assert_eq!(offer(&mut p, CORE, 2, Event::Attempt { base: tree(7), box_hash: core_box }), green);
    let waits = Err("a task is ready once its dependencies merged");
    assert_eq!(offer(&mut p, CLI, 0, Event::Ready), waits);
    let used = Event::Used { tokens: 1, wall_ms: 1 };
    assert_eq!(
        offer(&mut p, CORE, 1, used.clone()),
        Err("the event does not fit the task's state")
    );
    assert_eq!(offer(&mut p, CORE, 2, used), Err("the event is not about the attempt under way"));
}
