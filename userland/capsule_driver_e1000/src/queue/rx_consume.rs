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

//! Taking the frame at `head` once the part has marked it DD. A frame that
//! is split, errored, empty or oversized comes back with length 0 so the
//! caller still hands the slot back.

use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};

use crate::constants::queue::{RX_DESC_COUNT, RX_STATUS_DD, RX_STATUS_EOP};
use crate::constants::MAX_ETHERNET_FRAME;

use super::rx::RxRing;

// SAFETY anchor: `head` is held below RX_DESC_COUNT, and the ring is the DMA
// grant taken in `setup::dma`, RX_DESC_COUNT descriptors long.
impl RxRing {
    pub fn consume(&mut self) -> Option<(u16, u16)> {
        // SAFETY: the index only moves modulo RX_DESC_COUNT, so the descriptor it names is
        // inside the ring grant this ring was built on.
        let desc = unsafe { self.descriptor(self.head) };
        /*
         * The part writes these fields by DMA, so every read goes to memory. A
         * status read hoisted out of the poll loop would never see the
         * descriptor complete.
         */
        // SAFETY: `desc` is inside the ring grant; the read is volatile because the
        // part writes the slot by DMA and the value must come from memory.
        let status = unsafe { read_volatile(addr_of!((*desc).status)) };
        if status & RX_STATUS_DD == 0 {
            return None;
        }
        // Length, errors and the frame are only the part once DD is seen.
        nonos_libc::dma_rmb();
        // SAFETY: `desc` is inside the ring grant; the read is volatile because the
        // part writes the slot by DMA and the value must come from memory.
        let errors = unsafe { read_volatile(addr_of!((*desc).errors)) };
        // SAFETY: `desc` is inside the ring grant; the read is volatile because the
        // part writes the slot by DMA and the value must come from memory.
        let len = unsafe { read_volatile(addr_of!((*desc).length)) };
        let idx = self.head;
        // SAFETY: `desc` is inside the ring grant, and the part does not read the slot
        // again until the tail register is moved onto it.
        unsafe {
            write_volatile(addr_of_mut!((*desc).status), 0);
            write_volatile(addr_of_mut!((*desc).errors), 0);
        }
        self.head = (self.head + 1) % (RX_DESC_COUNT as u16);
        // A piece of a longer frame, or the last piece of one (`piecing`
        // still set from the piece before it), is let go like any other.
        let tail = self.piecing;
        self.piecing = status & RX_STATUS_EOP == 0;
        if status & RX_STATUS_EOP == 0
            || tail
            || errors != 0
            || len == 0
            || len as usize > MAX_ETHERNET_FRAME
        {
            return Some((idx, 0));
        }
        Some((idx, len))
    }
}
