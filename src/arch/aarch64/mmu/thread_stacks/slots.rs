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

//! The thread slots: where they start in the stack window, how many fit
//! in its one level 2 table, and which are taken, under one lock.

use spin::Mutex;

use super::super::geometry::{BLOCK_2M, ENTRIES};
use super::super::stack_window::{self, STACK_SIZE, STACK_SLOT, STACK_WINDOW};

pub(super) const PAGE_4K: u64 = 4096;
pub(super) const PAGES: usize = (STACK_SIZE / PAGE_4K) as usize;
/// The first window offset the table of no CPU stack covers.
pub(super) const FIRST_OFFSET: u64 = stack_window::CPU_L3_TABLES as u64 * BLOCK_2M;
/// The window one level 2 table spans 1 GiB of it.
const L2_SPAN: u64 = ENTRIES as u64 * BLOCK_2M;
pub const THREAD_SLOTS: usize = ((L2_SPAN - FIRST_OFFSET) / STACK_SLOT) as usize;

const _: () = assert!(FIRST_OFFSET.is_multiple_of(STACK_SLOT));

pub(super) struct Slots {
    used: [u64; THREAD_SLOTS.div_ceil(64)],
    next: usize,
}

impl Slots {
    pub(super) fn is_used(&self, slot: usize) -> bool {
        self.used[slot / 64] & (1 << (slot % 64)) != 0
    }

    pub(super) fn set(&mut self, slot: usize, used: bool) {
        let bit = 1 << (slot % 64);
        if used {
            self.used[slot / 64] |= bit;
        } else {
            self.used[slot / 64] &= !bit;
        }
    }

    pub(super) fn take(&mut self) -> Option<usize> {
        let slot = (0..THREAD_SLOTS)
            .map(|i| (self.next + i) % THREAD_SLOTS)
            .find(|&s| !self.is_used(s))?;
        self.next = (slot + 1) % THREAD_SLOTS;
        Some(slot)
    }
}

/// Every edit of the thread slots' tables happens under this lock.
pub(super) static SLOTS: Mutex<Slots> =
    Mutex::new(Slots { used: [0; THREAD_SLOTS.div_ceil(64)], next: 0 });

pub(super) fn slot_base(slot: usize) -> u64 {
    STACK_WINDOW + FIRST_OFFSET + slot as u64 * STACK_SLOT
}

/// How many thread slots are taken.
pub fn thread_stacks_in_use() -> usize {
    SLOTS.lock().used.iter().map(|w| w.count_ones() as usize).sum()
}
