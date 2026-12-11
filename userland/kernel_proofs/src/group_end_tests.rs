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

//! The threads of a capsule end with it (NKA-2026-009). MkKill of a capsule, or
//! its own MkExit, ended its leader alone, and its other threads ran on with
//! its capabilities. The teardown of a native leader now ends every live member
//! of its group, by the same teardown a kill uses, after the leader is a
//! zombie, so the teardown of no member comes back to it.

const TEARDOWN: &str = include_str!("../../../src/process/exit/teardown.rs");
const GROUP: &str = include_str!("../../../src/process/exit/group.rs");
const KILL: &str = include_str!("../../../src/syscall/microkernel/kill.rs");

#[test]
fn a_native_leaders_teardown_ends_its_group_after_it_is_a_zombie() {
    let zombie = TEARDOWN.find("*pcb.state.lock() = ProcessState::Zombie(exit_code);").expect("zombie");
    let leader = TEARDOWN
        .find("let native_leader = group == pid && crate::process::foreign::supervisor_of(pid).is_none();")
        .expect("the native leader");
    let end = TEARDOWN.find("super::group::end_members(pid, exit_code);").expect("the group ended");
    assert!(zombie < end && leader < end);
    assert!(TEARDOWN[..end].contains("if native_leader {"));
}

#[test]
fn every_live_member_and_only_a_member_is_ended_by_the_teardown_a_kill_uses() {
    let body = &GROUP[GROUP.find("pub(super) fn end_members(").expect("end_members")..];
    assert!(body.contains(".filter(|p| p.pid != leader && p.thread_group_id() == leader)"));
    assert!(body.contains("ProcessState::Zombie(_) | ProcessState::Terminated(_)"));
    assert!(body.contains("super::teardown::teardown(member, exit_code, true);"));
}

#[test]
fn mkkill_and_mkexit_reach_the_same_teardown() {
    assert!(KILL.contains("crate::process::exit::teardown(target, 128 + sig as i32, true);"));
    let exit = include_str!("../../../src/process/exit/exit_and_yield.rs");
    assert!(exit.contains("teardown(pid, exit_code, by_signal);"));
}
