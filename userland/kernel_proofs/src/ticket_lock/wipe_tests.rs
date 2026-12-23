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

//! The power-off wipe against a paging lock held by a CPU that halted
//! (NKA-2026-077). A capsule looping MkMunmap on every CPU held it at the
//! stop; one try found it held and the frames of every process went unwiped, and
//! the kernel-stack wipe that came after waited on it for ever. With every
//! other CPU halted the wipe takes it over, and its later takes are served;
//! that the wipe waits for the halt first is run in power_end.

use super::ticket::TicketMutex;
use super::{take, wait};

const SCRUB: &str = include_str!("../../../../src/memory/paging/manager/api/scrub.rs");
const UNMAP: &str = include_str!("../../../../src/syscall/microkernel/memory/va/unmap_range.rs");

#[test]
fn a_lock_held_and_waited_for_by_halted_cpus_is_taken_over_and_stays_in_order() {
    for waiting in 0..8u32 {
        let lock = TicketMutex::new(0u32);
        let held = core::mem::ManuallyDrop::new(take(&lock)); // a CPU halted holding it
        for _ in 0..waiting {
            let _ = lock.draw(); // CPUs halted waiting for it
        }
        assert!(lock.try_lock().is_none(), "the one try the wipe made");
        // SAFETY: the holder and the waiters above never run again.
        let mut over = unsafe { lock.take_over() };
        *over += 1;
        drop(over);
        for round in 0..3 {
            let mut again = wait(&lock, lock.draw());
            *again += 1;
            assert_eq!(*again, 2 + round, "{waiting} waiting: round {round}");
        }
        let _ = held;
    }
}

#[test]
fn only_a_halted_machine_has_its_lock_taken() {
    let scrub = &SCRUB[SCRUB.find("pub fn scrub_every_user_space(").expect("scrub")..];
    let over = scrub.find("if others_halted {").expect("the halted case");
    assert!(scrub[over..].contains("PAGING_MANAGER.take_over()"));
    assert!(scrub.contains("PAGING_MANAGER.try_lock()"));
}

#[test]
fn munmap_lets_interrupts_in_every_window_of_pages() {
    let walk = &UNMAP[UNMAP.find("for i in 0..pages as usize {").expect("the walk")..];
    assert!(walk.contains("if i % WINDOW_PAGES == 0 && i > 0 {\n            super::window::take_pending_interrupts();"));
}
