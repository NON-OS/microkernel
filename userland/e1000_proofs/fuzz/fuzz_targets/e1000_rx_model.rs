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

//! The documented reading of the ring that e1000_rx holds the driver to,
//! slot by slot, and the lengths it steers toward the bounds.

use super::*;

/// High byte 0xFF or 0xFE: within 128 of the frame bound or the end of the buffer,
/// where coverage alone rarely lands; any other pair is the raw word.
pub fn length(lo: u8, hi: u8) -> u16 {
    let near = |edge: usize| (edge as i32 + i32::from(lo as i8)) as u16;
    match hi {
        0xFF => near(MAX_ETHERNET_FRAME),
        0xFE => near(RX_BUFFER_LEN),
        _ => u16::from_le_bytes([lo, hi]),
    }
}

/// The documented reading of the ring, slot by slot.
pub struct Model {
    pub head: u16,
    pub piecing: bool,
    pub seen: [RxDesc; N],
}

impl Model {
    pub fn done(&self) -> bool {
        self.seen[self.head as usize].status & RX_STATUS_DD != 0
    }

    /// The length `consume` owes for slot `idx`; checks the slot was cleared.
    pub fn step(&mut self, ring: &Ring, idx: u16) -> u16 {
        assert_eq!(idx, self.head, "slots are taken in ring order");
        let d = self.seen[idx as usize];
        assert_ne!(d.status & RX_STATUS_DD, 0, "only a done slot is taken");
        let whole = d.status & RX_STATUS_EOP != 0 && !self.piecing && d.errors == 0;
        let fits = d.length != 0 && d.length as usize <= MAX_ETHERNET_FRAME;
        self.piecing = d.status & RX_STATUS_EOP == 0;
        let now = ring.desc(idx);
        assert_eq!((now.status, now.errors), (0, 0), "a taken slot is cleared");
        self.seen[idx as usize] = now;
        self.head = (self.head + 1) % N as u16;
        if whole && fits {
            d.length
        } else {
            0
        }
    }
}
