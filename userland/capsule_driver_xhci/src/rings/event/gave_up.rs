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

//! What a bulk wait saw when it gave up (controller/transfer/bulk/wait.rs),
//! kept on the ring for the line its request says once the endpoint is
//! recovered (server/handlers/bulk/gave_up_line.rs): where the wait was, the
//! interrupter's registers, and how long it waited. Addresses stay here;
//! the line tells only how far one TRB lies from another.

use super::state::EventRing;
use crate::constants::{ERDP_LO, TRB_BYTES, TRB_CYCLE};
use crate::regs::mmio_read32;

/// Dword 3 of a TRB holds its cycle bit.
const CYCLE_DWORD: u64 = 12;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GaveUp {
    /// The TRB the wait asked for.
    pub asked: u64,
    /// The TRB the last Transfer Event read in the wait named, if any.
    pub last_seen: Option<u64>,
    /// The dequeue index of the event ring, the cycle bit found in the TRB
    /// there, and the cycle this lap consumes.
    pub dequeue: usize,
    pub cycle_found: u8,
    pub cycle_wanted: u8,
    /// IMAN, the low dword of ERDP and USBSTS as read when it gave up.
    pub iman: u32,
    pub erdp_lo: u32,
    pub usbsts: u32,
    /// Milliseconds the wait lasted.
    pub waited_ms: u64,
}

impl EventRing {
    /// The cycle bit of the TRB at the dequeue index, written or not.
    pub fn cycle_at_dequeue(&self) -> u8 {
        let at = self.dequeue_index as u64 * TRB_BYTES as u64 + CYCLE_DWORD;
        // SAFETY: as in `has_event`: the dword lies inside the live segment.
        let d3 = unsafe { core::ptr::read_volatile((self.segment.user_va() + at) as *const u32) };
        (d3 & TRB_CYCLE) as u8
    }

    /// Keep what a wait on `intr_base` saw as it gave up.
    pub(crate) fn note_gave_up(&mut self, intr_base: u64, mut seen: GaveUp) {
        seen.dequeue = self.dequeue_index;
        seen.cycle_found = self.cycle_at_dequeue();
        seen.cycle_wanted = self.consumer_cycle;
        seen.iman = crate::regs::runtime::iman_read(intr_base);
        // SAFETY: ERDP of interrupter 0, inside the runtime page `read_layout`
        // checked lies in the mapped window, as `erdp_program` writes it.
        seen.erdp_lo = unsafe { mmio_read32(intr_base + ERDP_LO) };
        seen.usbsts =
            if self.op_base == 0 { 0 } else { crate::regs::op::usbsts_read(self.op_base) };
        self.gave_up = Some(seen);
    }

    /// What the last wait that gave up saw, once.
    pub fn take_gave_up(&mut self) -> Option<GaveUp> {
        self.gave_up.take()
    }
}
