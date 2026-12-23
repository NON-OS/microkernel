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

//! One command written into the I/O submission queue and its tail rung.

use core::ptr::write_volatile;

use super::constants::{IO_ENTRIES, SQ_BYTES};
use super::queue::IoQueue;
use crate::admin::Submission;
use crate::regs::Regs;

// Every slot below IO_ENTRIES lies in the submission queue's DMA region.
const _: () = assert!(IO_ENTRIES as u64 * core::mem::size_of::<Submission>() as u64 <= SQ_BYTES);

impl IoQueue {
    pub(super) fn submit(&mut self, regs: Regs, cmd: Submission) {
        let slot =
            self.sq.user_va() + (self.sq_tail as u64) * (core::mem::size_of::<Submission>() as u64);
        // SAFETY: `sq_tail` is below IO_ENTRIES (the assert above).
        unsafe { write_volatile(slot as *mut Submission, cmd) };
        self.sq_tail = (self.sq_tail + 1) % IO_ENTRIES;
        // The controller DMA-reads the submission entry only after it sees the
        // new tail in the doorbell. Order the entry store ahead of the doorbell
        // store so the device never fetches a stale or half-written command.
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        // SAFETY: the queue's tail doorbell lies below its completion head
        // doorbell, which bring-up checked fits the window
        // (ControllerInfo::doorbells_fit).
        unsafe { regs.w32(self.sq_db, self.sq_tail as u32) };
    }
}
