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

//! The teardown of a tool as steps over a table of records, with a child
//! that ends on its own and whose pid is used again before any step.

use alloc::vec::Vec;

const TOOL: u32 = 7;
const SHELL: u32 = 3;

/// `Finalize` is the queue and its drain, on any CPU at any later step.
#[derive(Clone, Copy)]
pub(super) enum Step {
    Zombie,
    List,
    End,
    Finalize,
}

struct Rec {
    pid: u32,
    parent: u32,
    group: u32,
    ended: bool,
    in_table: bool,
}

pub(super) struct World {
    recs: Vec<Rec>,
    listed: Vec<usize>,
}

/// The tool, a thread of it, two children of it and a stranger.
fn world() -> World {
    let rec = |pid, parent, group| Rec { pid, parent, group, ended: false, in_table: true };
    let recs =
        [(TOOL, SHELL, TOOL), (8, TOOL, TOOL), (9, TOOL, 9), (10, TOOL, 10), (11, SHELL, 11)];
    World {
        recs: recs.map(|(pid, parent, group)| rec(pid, parent, group)).into(),
        listed: Vec::new(),
    }
}

/// Child 9 ends on its own, is finalized, and a stranger takes its pid.
fn child_ends_and_pid_is_used_again(w: &mut World) {
    w.recs[2].ended = true;
    w.recs[2].in_table = false;
    w.recs.push(Rec { pid: 9, parent: SHELL, group: 9, ended: false, in_table: true });
}

pub(super) fn run(order: &[Step], by_pid: bool, other_at: usize) -> World {
    let mut w = world();
    for (i, step) in order.iter().enumerate() {
        if i == other_at {
            child_ends_and_pid_is_used_again(&mut w);
        }
        match step {
            Step::Zombie => w.recs[0].ended = true,
            Step::List => {
                let r = &w.recs;
                w.listed = (0..r.len())
                    .filter(|&i| r[i].in_table && r[i].parent == TOOL && r[i].group != TOOL)
                    .collect();
            }
            Step::End => {
                for i in w.listed.clone() {
                    let target = if by_pid {
                        let pid = w.recs[i].pid;
                        w.recs.iter().rposition(|r| r.in_table && r.pid == pid)
                    } else {
                        Some(i).filter(|&i| w.recs[i].parent == TOOL)
                    };
                    if let Some(t) = target {
                        w.recs[t].ended = true;
                    }
                }
            }
            Step::Finalize => {
                w.recs[0].in_table = false;
                let left = w.recs.iter_mut().filter(|r| r.in_table && r.parent == TOOL);
                left.for_each(|r| r.parent = 1);
            }
        }
    }
    w
}

/// Every child of the tool outside its group ended, the thread and the
/// strangers untouched, none outside the group left alive under pid 1: the
/// threads end with their leader by a rule of their own (exit/group.rs).
pub(super) fn holds(w: &World) -> bool {
    let children_ended = w.recs[2].ended && w.recs[3].ended;
    let others_kept =
        !w.recs[1].ended && !w.recs[4].ended && w.recs.get(5).map_or(true, |r| !r.ended);
    let none_to_init = w.recs.iter().all(|r| r.group == TOOL || r.parent != 1 || r.ended);
    children_ended && others_kept && none_to_init
}
