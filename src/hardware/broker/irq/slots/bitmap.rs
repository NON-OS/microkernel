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

//! Which broker vectors are taken: one bit each in an `AtomicU64`, so the
//! 64-vector pool fits, taken one at a time or as a run of consecutive
//! vectors for MSI-X, each change a compare and swap.

use core::sync::atomic::{AtomicU64, Ordering};

use crate::arch::interrupt::broker::BROKER_VEC_COUNT;

// One bit per broker vector. The pool is sized so a `u64` is always
// exactly enough; the const-assert keeps that honest.
const _: () = assert!(BROKER_VEC_COUNT <= 64);
static SLOT_BITMAP: AtomicU64 = AtomicU64::new(0);

#[inline]
fn mask_for(slot: usize) -> u64 {
    1u64 << slot
}

#[inline]
fn run_mask(base: usize, n: usize) -> u64 {
    if n == 64 && base == 0 {
        u64::MAX
    } else {
        ((1u64 << n) - 1) << base
    }
}

pub(in crate::hardware::broker::irq) fn try_alloc_slot() -> Option<usize> {
    loop {
        let cur = SLOT_BITMAP.load(Ordering::Acquire);
        let mut idx = None;
        for i in 0..BROKER_VEC_COUNT {
            if cur & mask_for(i) == 0 {
                idx = Some(i);
                break;
            }
        }
        let i = idx?;
        let new = cur | mask_for(i);
        if SLOT_BITMAP.compare_exchange(cur, new, Ordering::AcqRel, Ordering::Acquire).is_ok() {
            return Some(i);
        }
    }
}

// Reserve `count` consecutive free slots and return the base index.
// Returns `None` if the count is zero, exceeds the pool, or no run
// of that length is currently free. CAS-retried so concurrent
// callers do not corrupt the bitmap.
pub(in crate::hardware::broker::irq) fn try_alloc_contiguous(count: usize) -> Option<usize> {
    if count == 0 || count > BROKER_VEC_COUNT {
        return None;
    }
    loop {
        let cur = SLOT_BITMAP.load(Ordering::Acquire);
        let mut found = None;
        let mut base = 0usize;
        while base + count <= BROKER_VEC_COUNT {
            let mask = run_mask(base, count);
            if cur & mask == 0 {
                found = Some(base);
                break;
            }
            base += 1;
        }
        let b = found?;
        let new = cur | run_mask(b, count);
        if SLOT_BITMAP.compare_exchange(cur, new, Ordering::AcqRel, Ordering::Acquire).is_ok() {
            return Some(b);
        }
    }
}

// A slot past the pool names no vector: freeing it frees nothing.
pub(in crate::hardware::broker::irq) fn free_slot(idx: usize) {
    if idx >= BROKER_VEC_COUNT {
        return;
    }
    SLOT_BITMAP.fetch_and(!mask_for(idx), Ordering::AcqRel);
}

// A run that is empty, or whose end passes the pool or `usize`, frees nothing.
pub(in crate::hardware::broker::irq) fn free_contiguous(base: usize, count: usize) {
    if count == 0 || base.checked_add(count).is_none_or(|end| end > BROKER_VEC_COUNT) {
        return;
    }
    SLOT_BITMAP.fetch_and(!run_mask(base, count), Ordering::AcqRel);
}
