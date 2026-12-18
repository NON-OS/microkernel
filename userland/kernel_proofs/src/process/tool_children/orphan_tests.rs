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

//! A child of a tool the list missed, or one dead already whose threads run
//! on (adr/0006-clang-lld-image-bound-tool-children.md, the backstop): its
//! group is flagged and it takes parent 0, so it is given to no one, pid 1
//! least, and no process that takes the pid of the tool again is its parent.

use super::super::local_build::{at, body};

const INIT: &str = include_str!("../../../../../src/process/core/init.rs");
const ENDING: &str = include_str!("../../../../../src/process/core/ending.rs");
const CHILDREN: &str = include_str!("../../../../../src/process/exit/tool_children.rs");
const FINALIZE: &str = include_str!("../../../../../src/process/exit/finalize.rs");

#[test]
fn the_reparent_flags_the_children_of_a_marked_leader_before_any_goes_to_pid_1() {
    let f = body(INIT, "pub fn reparent_orphans(");
    let tool = "dead.hold.tool.load(Ordering::Acquire) && dead.thread_group_id() == dead.pid";
    let flags = "tool && child.thread_group_id() != dead.pid && super::ending::flag_orphan(&child)";
    assert!(at(f, tool) < at(f, flags) && at(f, flags) < at(f, "continue;"));
    assert!(at(f, "continue;") < at(f, "child.ppid.store(1, Ordering::Release);"));
    let fin = body(FINALIZE, "pub(super) fn finalize_teardown(");
    assert!(fin.contains("reparent_orphans(&pcb);"), "by the record");
}

#[test]
fn an_orphan_takes_parent_0_only_once_its_group_is_flagged() {
    let f = body(ENDING, "pub(crate) fn flag_orphan(");
    let parent_0 = at(f, "child.ppid.store(0, Ordering::Release);");
    assert!(at(f, "if exempt(child) {") < parent_0 && parent_0 < at(f, "flag_group(child)"));
    let g = body(ENDING, "pub(crate) fn flag_group(");
    assert!(!g.contains("    flag(pcb);"), "a record gone from the table is never counted");
}

#[test]
fn a_listed_child_dead_already_has_its_group_flagged_after_its_teardown() {
    let e = body(CHILDREN, "pub(super) fn end(");
    let dead = at(
        e,
        "matches!(*child.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_));",
    );
    let ended = at(e, "super::teardown::end_record(&child, ENDED_WITH_TOOL, true, false);");
    assert!(dead < ended && ended < at(e, "if dead {"));
    assert!(at(e, "if dead {") < at(e, "crate::process::core::ending::flag_orphan(&child);"));
}
