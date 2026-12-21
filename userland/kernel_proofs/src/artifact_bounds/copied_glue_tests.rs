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

//! The kernel guard of the shelf (capsule_load/copied.rs), read as text: a
//! copy dropped on an error leaves the shelf, the teardown empties every
//! slot of the thread with no bytes freed under the lock, and whether the
//! thread is alive is asked in the hold that takes the slot.

const COPIED: &str = include_str!("../../../../src/syscall/microkernel/capsule_load/copied.rs");

fn body<'a>(start: &str) -> &'a str {
    let from = COPIED.find(start).expect("the function");
    let len = COPIED[from..].find("\n}\n").expect("its end");
    &COPIED[from..from + len]
}

#[test]
fn a_copy_dropped_on_an_error_leaves_the_shelf() {
    let drop = body("impl Drop for Copied {");
    assert!(drop.contains("let bytes = shelf().lock().close(ticket);\n        drop(bytes);"));
}

#[test]
fn the_teardown_empties_every_slot_and_frees_outside_the_lock() {
    let forget = body("pub(crate) fn forget(pid: u32) {");
    assert!(forget.contains("loop {"), "one slot of five");
    assert!(forget.contains("let bytes = crate::smp::lock_responsive(shelf).forget_one(pid);"));
    let freed = forget.find("drop(bytes);").expect("the free");
    let held = forget.find("forget_one(pid);").expect("the hold");
    assert!(held < freed, "freed in the statement that holds the lock");
}

#[test]
fn whether_the_thread_is_alive_is_asked_in_the_hold_that_takes_the_slot() {
    let keep = body("pub(crate) fn keep(bytes: Vec<u8>)");
    assert!(keep.contains("let alive = || thread == 0 || crate::process::exit::alive(thread);"));
    assert!(keep.contains("shelf().lock().keep(thread, alive, bytes);"));
    assert_eq!(keep.matches("alive(").count(), 1, "asked before the hold");
}
