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

//! The lock of an address space (space_lock.rs, space_claims.rs): callers
//! of two spaces never wait on each other, callers of one space hold it one
//! at a time, and no run sticks (space_model.rs). The striped lock it
//! replaced is found making one space wait on another. The source: a waiter
//! takes its interrupts between tries, and the lock is the slot claimed.

use super::space_model::{run, Pick, Seen, N};

const LOCK: &str = include_str!("../../../../src/syscall/microkernel/memory/space_lock.rs");
const MMAP: &str = include_str!("../../../../src/syscall/microkernel/memory/mmap.rs");
const MPROTECT: &str = include_str!("../../../../src/syscall/microkernel/memory/mprotect.rs");
const MUNMAP: &str = include_str!("../../../../src/syscall/microkernel/memory/munmap.rs");

fn at(src: &str, what: &str) -> usize {
    src.find(what).unwrap_or_else(|| panic!("{what:?} not in the kernel source"))
}

const K: u32 = N as u32;

#[test]
fn two_spaces_never_wait_on_each_other() {
    for asids in [[1, 2, 3], [1, 1 + K, 2], [1, 1 + K, 1 + 2 * K], [1, 1, 1 + K], [2, 1, 2]] {
        assert_eq!(run(&asids, Pick::Claim), Seen::default(), "{asids:?}");
    }
}

#[test]
fn one_space_is_held_by_one_caller_at_a_time() {
    for asids in [[1, 1, 1], [1, 1 + K, 1], [K, K, 2 * K]] {
        let seen = run(&asids, Pick::Claim);
        assert!(!seen.shared && !seen.stuck, "{asids:?}: {seen:?}");
    }
}

#[test]
fn the_stripes_made_one_space_wait_on_another() {
    let seen = run(&[1, 1 + K], Pick::Stripe);
    assert!(seen.crossed && !seen.shared, "{seen:?}");
}

#[test]
fn a_slot_is_free_while_the_slots_are_as_many_as_the_callers() {
    assert!(!run(&[1, 2, 3], Pick::Claim).no_slot);
    assert!(run(&[1, 2, 3, 4], Pick::Claim).no_slot, "the bound is tight");
    assert!(LOCK.contains("const SLOTS: usize = MAX_CPUS;"));
}

#[test]
fn a_waiter_takes_its_interrupts_between_tries() {
    let hold = &LOCK[at(LOCK, "fn hold(asid: u32)")..at(LOCK, "fn between_tries()")];
    assert_eq!(hold.matches("between_tries();").count(), 2, "the claim and the lock");
    assert!(!LOCK.contains("lock_responsive(&SPACES") && !LOCK.contains("SPACES[asid"));
    let between = &LOCK[at(LOCK, "fn between_tries()")..];
    let window = at(between, "take_pending_interrupts();");
    assert!(window < at(between, "serve_shootdowns();"));
}

#[test]
fn the_lock_is_the_slot_the_exact_asid_claims() {
    let claim = at(LOCK, "lock_responsive(&CLAIMS).claim(asid)");
    let lock = at(LOCK, "let lock = &SPACES[slot % SLOTS];");
    assert!(claim < lock && !LOCK.contains("asid as usize %"));
    let drop = &LOCK[at(LOCK, "impl Drop for SpaceHeld")..];
    assert!(at(drop, "drop(self.held.take());") < at(drop, ".release(self.slot);"));
}

/// The space lock is the first a call takes, so a waiter holds nothing.
#[test]
fn the_space_lock_is_taken_before_any_other() {
    assert!(at(MPROTECT, "hold_own()") < at(MPROTECT, "busy::begin("));
    assert!(at(MUNMAP, "hold_own()") < at(MUNMAP, "let gone = unmap_range("));
    assert!(at(MMAP, "hold_own()") < at(MMAP, "any_mapped("));
}
