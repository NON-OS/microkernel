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
//! The records the trace proofs draw: a context of one building and one
//! capsule, and one record of each kind the city draws, each meant to show
//! on that context.

use nonos_eventlog::*;

pub fn context() -> Vec<Event<'static>> {
    let edit =
        Edit { task: 3, agent: 2, added: 300, removed: 0, size: 9000, path: "src/net/wire.rs" };
    let start = CapsuleStart { pid: 41, caps: 0x1819, measurement: [9; 32], capsule: "hello" };
    vec![Event::Edit(edit), Event::CapsuleStart(start)]
}

/// One of each kind the city draws, each meant to show on the context.
pub fn drawn() -> Vec<(&'static str, Event<'static>)> {
    let close = TaskClose { task: 3, agent: 2, outcome: Outcome::Done };
    let tests = TestRun {
        task: 3,
        passed: 9,
        failed: 3,
        ignored: 0,
        duration_ms: 1,
        sealed: true,
        suite: "wire",
    };
    let edit = Edit { task: 4, agent: 5, added: 40, removed: 0, size: 900, path: "src/ui/view.rs" };
    let open = TaskOpen { task: 6, agent: 7, role: Role::Planner, parent: 6, title: "plan" };
    let receipt = [7; 32];
    let mut all = vec![
        ("task_open", Event::TaskOpen(open)),
        ("task_close", Event::TaskClose(close)),
        ("edit", Event::Edit(edit)),
        ("test_run", Event::TestRun(tests)),
        (
            "build_done",
            Event::BuildDone(BuildDone {
                task: 3,
                ok: true,
                duration_ms: 1,
                artifact: [1; 32],
                receipt,
                target: "t",
            }),
        ),
    ];
    all.extend(super::samples_landmarks::machine());
    all.extend(super::samples_landmarks::owner());
    all
}
