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

//! The reported free (allocator/reported.rs) answers as free_contiguous does
//! (free_run.rs, and the free of one bit at a time it replaced) on every
//! input: `Freed` with every frame of the run zeroed, `Kept` with nothing
//! written under a hold, `Refused` with nothing zeroed and no bit changed.

use super::alloc_support::{Map, Rng, BASE, PAGE};
use super::allocator::{free_run, FreeReport};
use super::quarantine;
use super::reported_tests::checked_free;
use crate::memory::phys::error::PhysAllocError;

/// free_contiguous as the kernel made it, one bit at a time.
fn old_free(used: &[bool], held: bool, addr: u64, n: usize) -> FreeReport {
    let refuse = FreeReport::Refused;
    if n == 0 {
        return FreeReport::Freed;
    }
    if addr < BASE {
        return refuse(PhysAllocError::AddressBelowRange);
    }
    if !(addr - BASE).is_multiple_of(PAGE) {
        return refuse(PhysAllocError::AddressNotAligned);
    }
    let i = ((addr - BASE) / PAGE) as usize;
    if i.checked_add(n).is_none_or(|end| end > used.len()) {
        return refuse(PhysAllocError::RangeBeyondManaged);
    }
    if !used[i..i + n].iter().all(|&u| u) {
        return refuse(PhysAllocError::DoubleFree);
    }
    [FreeReport::Freed, FreeReport::Kept][held as usize]
}

#[test]
fn the_reported_free_answers_as_free_contiguous_on_every_input() {
    let mut r = Rng(0xBF58_476D_1CE4_E5B9);
    for round in 0..4000 {
        quarantine::clear();
        let len = 1 + r.below(200);
        let used: Vec<bool> = (0..len).map(|_| r.below(4) != 0).collect();
        let addr = match r.below(10) {
            0 => BASE - PAGE,
            1 => BASE + 1 + r.below(len) as u64,
            _ => Map::addr(r.below(len + 1)),
        };
        let n = if r.below(30) == 0 { usize::MAX } else { r.below(len / 2 + 2) };
        let held = r.below(5) == 0;
        if held {
            quarantine::hold(Map::addr(r.below(len)), PAGE * (1 + r.below(8)) as u64);
        }
        let meets = quarantine::held_top(addr, (n as u64).saturating_mul(PAGE)).is_some();
        let want = old_free(&used, meets, addr, n);
        let (mut a, mut b) = (Map::of(&used), Map::of(&used));
        let plain = free_run(&mut a.s, addr, n, false);
        let (got, zeroed) = checked_free(&mut b, addr, n, 0);
        assert_eq!((plain, got), (want, want), "round {round}");
        assert_eq!(a.used(), b.used(), "round {round}");
        let run: Vec<u64> = (0..n.min(len)).map(|j| addr + j as u64 * PAGE).collect();
        match got {
            FreeReport::Freed => assert_eq!(zeroed, run),
            FreeReport::Kept => assert!(zeroed.is_empty() && b.used() == used),
            FreeReport::Refused(_) => assert!(zeroed.is_empty() && b.used() == used),
        }
    }
    quarantine::clear();
}
