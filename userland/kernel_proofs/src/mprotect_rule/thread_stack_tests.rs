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

//! The calls a thread start makes, through the kernel call path
//! (protect_rule.rs call_pages, then protect_range.rs protect): musl maps a
//! thread stack PROT_NONE, every page present, and asks mprotect for all of
//! it past the guard, read and write; OCaml 5 commits and gives back a
//! domain minor heap the same way over a PROT_NONE reservation of 32 MiB,
//! more than one chunk. Each must answer 0, leave the guard as it was and
//! change every page asked, or pthread_create fails and a Domain.spawn with
//! it ("failed to create domain thread").

use super::super::consts::{PAGE_SIZE, PROT_READ, PROT_WRITE};
use super::super::protect_range::protect;
use super::super::protect_rule::call_pages;
use super::range_model::{changed, model, BASE};

const RW: u32 = PROT_READ | PROT_WRITE;
const GUARD: u64 = 0x2000;
const PAGE: u64 = PAGE_SIZE as u64;

/// mprotect as the C library asks it: the bounds of the call, then the
/// call; 0, or the errno the kernel answers.
fn mprotect(pages: u64, to: u32, addr: u64, len: u64) -> (i64, Vec<usize>) {
    let m = model(pages, to);
    let answer = match call_pages(addr, len as usize, to) {
        Ok(Some((start, count))) => protect(&m, start, count, to).map_or_else(i64::from, |()| 0),
        Ok(None) => 0,
        Err(_) => -22,
    };
    (answer, changed(&m))
}

#[test]
fn a_thread_stack_is_made_writable_past_its_guard() {
    for size in [0x22000u64, 0x23000, 0x82000, 0x80_2000] {
        let pages = size / PAGE;
        let (answer, done) = mprotect(pages, RW, BASE + GUARD, size - GUARD);
        assert_eq!(answer, 0, "stack of {size:#x}");
        let past_guard: Vec<usize> = ((GUARD / PAGE) as usize..pages as usize).collect();
        assert_eq!(done, past_guard, "stack of {size:#x}: the guard stays PROT_NONE");
    }
}

#[test]
fn a_minor_heap_is_committed_and_given_back_over_its_reservation() {
    let whole = 32u64 << 20;
    let pages = whole / PAGE;
    let (answer, done) = mprotect(pages, RW, BASE + (2 << 20), 2 << 20);
    assert_eq!(answer, 0, "one domain of the reservation");
    assert_eq!(done.len() as u64, (2 << 20) / PAGE);
    assert_eq!(mprotect(pages, RW, BASE, whole), (0, (0..pages as usize).collect()));
    assert_eq!(mprotect(pages, 0, BASE, whole).0, 0, "given back, PROT_NONE");
}
