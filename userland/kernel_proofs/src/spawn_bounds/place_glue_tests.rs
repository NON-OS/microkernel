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

//! The line of a refused place (from_vfs/load/child_refused.rs), and where
//! the kernel gives places and bytes back: the teardown of a thread, once
//! it is a zombie (process/exit/forget.rs, teardown.rs).

use super::child_pending::PLACES;
use super::child_place::Refused;
use super::child_refused::line;

const FORGET: &str = include_str!("../../../../src/process/exit/forget.rs");
const TEARDOWN: &str = include_str!("../../../../src/process/exit/teardown.rs");
const LIMITS: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs"
);
const HOLD: &str = include_str!("../../../../src/syscall/microkernel/capsule_load/hold.rs");

#[test]
fn a_bound_and_a_full_table_print_different_lines() {
    let bound = line(7, true, 2, &Refused::Bound(4)).expect("a line");
    let want = "[SPAWN-LIMIT] parent pid=7 tool=true live children=4 depth=2 refused";
    assert_eq!(bound, want);
    let full = line(7, false, 1, &Refused::Full).expect("a line");
    let want =
        format!("[SPAWN-LIMIT] parent pid=7 place table full ({PLACES} spawns in flight) refused");
    assert_eq!(full, want);
    assert!(!full.contains("live children") && !full.contains("depth="));
    assert_eq!(line(7, false, 1, &Refused::Ended), None, "a dead thread prints nothing");
}

#[test]
fn the_teardown_gives_both_back_once_the_thread_is_a_zombie() {
    for call in [
        "crate::syscall::microkernel::capsule_load::give_back(pid);",
        "crate::kernel_core::process_spawn::capsule_spawn::give_back_places(pid);",
    ] {
        assert_eq!(FORGET.matches(call).count(), 1, "{call}");
    }
    let at = |s: &str| TEARDOWN.find(s).unwrap_or_else(|| panic!("{s}"));
    assert!(
        at("*pcb.state.lock() = ProcessState::Zombie(exit_code);") < at("forget::forget(pid);")
    );
    assert!(LIMITS.contains("lock_responsive(&PENDING).forget(pid);"));
    assert!(HOLD.contains("lock_responsive(&LEDGER).forget(pid);"));
}

#[test]
fn each_reserve_asks_whether_its_thread_is_alive() {
    let alive = "|| thread == 0 || crate::process::exit::alive(thread)";
    assert!(HOLD.contains(&format!("let alive = {alive};")));
    assert!(HOLD.contains("reserve(&LEDGER, thread, group, alive, total, admitted)"));
    let place = "|| who.thread == 0 || crate::process::exit::alive(who.thread)";
    assert!(LIMITS.contains(&format!("let alive = {place};")));
    assert!(LIMITS.contains("let who = Asker { parent, thread: thread() };"));
    assert!(LIMITS.contains("crate::process::current_pid().unwrap_or(0)"));
}
