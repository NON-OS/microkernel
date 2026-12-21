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

//! Taking the next frame off the receive ring once the part has written
//! its slot back, and putting the slot back in read format for the part.

use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};

use crate::constants::queue::RX_DESC_COUNT;
use crate::constants::rx_bits::RXD_STAT_EOP;

use super::rx::RxRing;
use super::rx_wb::{parse, Rx};

/*
 * SAFETY anchor for every unsafe in this file: `descriptor(self.head)` is in
 * the ring grant because `head` only ever moves modulo RX_DESC_COUNT here.
 */
impl RxRing {
    /// The slot at the head once the part has written it back, with the
    /// frame length or 0 for a slot to recycle. The descriptor is put back
    /// in read format at once, since write-back overwrote the buffer address;
    /// the part only sees it again when the caller moves RDT onto it.
    pub fn consume(&mut self) -> Option<(u16, u16)> {
        // SAFETY: the index only moves modulo RX_DESC_COUNT, so the descriptor it names is
        // inside the ring grant this ring was built on.
        let desc = unsafe { self.descriptor(self.head) };
        // The part writes by DMA: every read goes to memory, none is hoisted.
        // SAFETY: `desc` is inside the ring grant; the read is volatile because the
        // part writes the slot by DMA and the value must come from memory.
        if unsafe { read_volatile(addr_of!((*desc).staterr)) } == 0 {
            return None;
        }
        // Length and the full status are the only once status of the part is seen.
        nonos_libc::dma_rmb();
        // SAFETY: `desc` is inside the ring grant; the read is volatile because the
        // part writes the slot by DMA and the value must come from memory.
        let staterr = unsafe { read_volatile(addr_of!((*desc).staterr)) };
        // SAFETY: `desc` is inside the ring grant; the read is volatile because the
        // part writes the slot by DMA and the value must come from memory.
        let length = unsafe { read_volatile(addr_of!((*desc).length)) };
        let parsed = parse(staterr, length);
        if parsed == Rx::NotDone {
            return None;
        }
        // A piece of a longer frame, or the last piece of one (`piecing`
        // still set from the piece before it), is let go like any other.
        let tail = self.piecing;
        self.piecing = staterr & RXD_STAT_EOP == 0;
        let len = match parsed {
            Rx::Frame(n) if !tail => n,
            _ => 0,
        };
        let idx = self.head;
        // SAFETY: `desc` is inside the ring grant, and the part does not read the slot
        // again until the tail register is moved onto it.
        unsafe {
            write_volatile(addr_of_mut!((*desc).buffer_addr), self.buffer_phys(idx));
            write_volatile(addr_of_mut!((*desc).staterr), 0);
            write_volatile(addr_of_mut!((*desc).length), 0);
            write_volatile(addr_of_mut!((*desc).vlan), 0);
        }
        self.head = (self.head + 1) % (RX_DESC_COUNT as u16);
        Some((idx, len))
    }
}
