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

//! The kernel text that keeps the order the model in `model_tests.rs`
//! proves: the mark read before the zombie store, the list taken before
//! the finalize is queued, each child ended by its record and not retained.

use super::super::local_build::{at, body};

const TEARDOWN: &str = include_str!("../../../../../src/process/exit/teardown.rs");
const CHILDREN: &str = include_str!("../../../../../src/process/exit/tool_children.rs");

#[test]
fn teardown_reads_the_mark_before_the_zombie_and_lists_before_the_queue() {
    let f = body(TEARDOWN, "pub(super) fn end_record(");
    let mark = at(f, "let tool = pcb.hold.tool.load(Ordering::Acquire);");
    let zombie = at(f, "*pcb.state.lock() = ProcessState::Zombie(exit_code);");
    let list = at(f, "let children = super::tool_children::list(pcb, tool);");
    let end = at(f, "super::tool_children::end(pid, children);");
    let queue = at(f, "super::pending::enqueue(pid);");
    assert!(mark < zombie && zombie < list && list < end && end < queue);
}

#[test]
fn a_child_ended_with_its_tool_is_not_retained() {
    let f = body(TEARDOWN, "pub(super) fn end_record(");
    assert!(f.contains("let leader = group == 0 || group == pid;"));
    assert!(f.contains(
        "if !keep || !crate::process::stdio_route::kept_after_end(pcb.parent_pid(), leader) {"
    ));
    let e = body(CHILDREN, "pub(super) fn end(");
    assert!(e.contains("end_record(&child, ENDED_WITH_TOOL, true, false);"));
}

#[test]
fn only_a_marked_leader_lists_and_only_children_outside_its_group() {
    let l = body(CHILDREN, "pub(super) fn list(");
    assert!(
        l.contains("if !tool || pcb.thread_group_id() != pcb.pid {\n        return Vec::new();")
    );
    assert!(l.contains("children.retain(|c| c.thread_group_id() != pcb.pid);"));
    let e = body(CHILDREN, "pub(super) fn end(");
    assert!(e.contains("if child.parent_pid() != tool {\n            continue;"));
}
