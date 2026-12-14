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

//! The claim of a slot for the lock of an address space is bounded
//! (space_claims.rs claim_within), run here as the kernel runs it: a
//! caller that finds every slot had by another space gives up after
//! CLAIM_TRIES tries instead of spinning for ever, and holds nothing; the
//! source then answers EAGAIN before any change, and feeds the wait for
//! the lock itself to the stuck-spin report.

use std::cell::Cell;

use super::super::space_claims::{claim_within, Claims, CLAIM_TRIES};

const LOCK: &str = include_str!("../../../../src/syscall/microkernel/memory/space_lock.rs");
const MMAP: &str = include_str!("../../../../src/syscall/microkernel/memory/mmap.rs");
const MPROTECT: &str = include_str!("../../../../src/syscall/microkernel/memory/mprotect.rs");
const MUNMAP: &str = include_str!("../../../../src/syscall/microkernel/memory/munmap.rs");

fn at(src: &str, what: &str) -> usize {
    src.find(what).unwrap_or_else(|| panic!("{what:?} not in the kernel source"))
}

#[test]
fn a_full_table_gives_up_after_the_bound_and_claims_nothing() {
    let mut claims = Claims::<2>::new();
    assert!(claims.claim(1).is_some() && claims.claim(2).is_some());
    let before = claims.clone();
    let (tries, waits) = (Cell::new(0u32), Cell::new(0u32));
    let got = claim_within(
        || {
            tries.set(tries.get() + 1);
            assert!(tries.get() <= CLAIM_TRIES, "the claim spins past its bound");
            claims.claim(3)
        },
        || waits.set(waits.get() + 1),
    );
    assert_eq!((got, tries.get(), waits.get()), (None, CLAIM_TRIES, CLAIM_TRIES));
    assert!(claims == before, "a failed claim leaves the table as it was");
}

#[test]
fn a_slot_freed_while_waiting_is_taken() {
    let mut claims = Claims::<1>::new();
    let slot = claims.claim(1);
    let tries = Cell::new(0u32);
    let got = claim_within(
        || {
            tries.set(tries.get() + 1);
            if tries.get() == 5 {
                claims.release(slot.unwrap_or(0));
            }
            claims.claim(2)
        },
        || {},
    );
    assert_eq!((got, tries.get()), (Some(0), 5));
    assert_eq!(claim_within(|| Some(4), || panic!("no wait after a claim")), Some(4));
}

#[test]
fn no_slot_answers_eagain_before_any_change() {
    let hold = &LOCK[at(LOCK, "fn hold(asid: u32)")..at(LOCK, "fn between_tries()")];
    let none = at(hold, "claim_within(|| lock_responsive(&CLAIMS).claim(asid), between_tries)");
    assert!(none < at(hold, "println(b\"[SPACE] no lock slot free, EAGAIN\");"));
    assert!(LOCK.contains("let held = hold(asid).ok_or(ERRNO_AGAIN)?;"));
    // The whole arm, so one that goes on to map without the lock is caught.
    let mmap = at(
        MMAP,
        "let held = match hold_own() {\n        Ok(held) => held,\n        Err(errno) => {\n            \
         if allocator_owned && !release_va(base, pages) {\n                \
         crate::sys::serial::println(b\"[MMAP] release_va_failed\");\n            }\n            \
         return errno;\n        }\n    };",
    );
    assert!(mmap < at(MMAP, "any_mapped(") && mmap < at(MMAP, "map_fresh("));
    assert!(at(MUNMAP, "Err(errno) => return errno,") < at(MUNMAP, "unmap_range("));
    let mprotect = at(MPROTECT, "Err(errno) => return errno,");
    assert!(mprotect < at(MPROTECT, "busy::begin(") && mprotect < at(MPROTECT, "protect(&own,"));
}

#[test]
fn a_long_wait_for_the_space_lock_is_reported() {
    let hold = &LOCK[at(LOCK, "fn hold(asid: u32)")..at(LOCK, "fn between_tries()")];
    let begin = at(hold, "let mut wait = LongWait::begin(lock);");
    let taken = at(hold, "wait.taken();");
    let again = at(hold, "wait.again();");
    assert!(at(hold, "let number = lock.draw();") < begin && begin < taken && taken < again);
}
