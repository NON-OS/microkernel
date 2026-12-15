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
//! The allowance of a tool (adr/0006-clang-lld-image-bound-plan-run.md):
//! TOOL_CHILDREN live children at once, where any other parent has
//! MAX_LIVE_CHILDREN, read of the tool mark of the very pid counted, the
//! attributed parent each form passes, which in the signed form is the
//! process of the caller, never its thread.

use super::child_bounds::{live_children, refused, Seen, MAX_LIVE_CHILDREN, TOOL_CHILDREN};

const LIMITS: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs"
);
const SIGNED: &str =
    include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs");

#[test]
fn a_tool_is_refused_at_four_live_children_and_any_other_parent_at_sixty_four() {
    assert_eq!(TOOL_CHILDREN, 4);
    let all: Vec<Seen> = (0..4).map(|_| Seen { parent: 7, leader: true, ended: false }).collect();
    assert!(!refused(live_children(all[..3].to_vec(), 7), 1, true));
    assert!(refused(live_children(all, 7), 1, true), "a fifth live child of a tool");
    assert!(!refused(4, 1, false) && !refused(MAX_LIVE_CHILDREN - 1, 1, false));
    assert!(refused(MAX_LIVE_CHILDREN, 1, false));
}

#[test]
fn check_reads_the_tool_mark_of_the_pid_it_counts() {
    let check = LIMITS.split("pub(super) fn check(parent: u32)").nth(1).expect("check");
    let check = check.split("pub(super) fn still").next().expect("check alone");
    let tool = check.find("let tool = crate::process::tool(parent);").expect("the tool mark");
    let held =
        check.find("child_place::reserve(&PENDING, who, alive, || live(parent)").expect("held");
    let asked = check.find("refused(live, depth, tool)").expect("asked");
    assert!(tool < asked && asked < held, "the bound of the pid counted, under the lock");
    assert!(!check.contains("current_pid") && !check.contains("current_process_id"));
    let live = LIMITS.split("fn live(parent: u32) -> usize").nth(1).expect("live");
    assert!(
        live.contains("get_children_of(parent)") && live.contains("live_children(seen, parent)")
    );
    let signed = "AttestedParent::own_process().ok_or(LoadError::BeyondParent)?;\n    \
                  let hold = super::child_limits::check(parent.pid())?;";
    assert!(SIGNED.contains(signed), "the signed form counts the process of the caller");
}
