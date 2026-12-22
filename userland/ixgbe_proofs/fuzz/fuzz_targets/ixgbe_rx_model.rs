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

//! The documented reading of the ring that ixgbe_rx holds the driver to,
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
    pub dropped: u32,
    pub seen: [RxDesc; N],
}

impl Model {
    pub fn done(&self) -> bool {
        self.seen[self.head as usize].staterr & RXD_STAT_DD != 0
    }

    /// The length `consume` owes for slot `idx`; checks the slot was rearmed.
    pub fn step(&mut self, mem: &Memory, idx: u16) -> u16 {
        assert_eq!(idx, self.head, "slots are taken in ring order");
        let (s, n) = (self.seen[idx as usize].staterr, self.seen[idx as usize].length);
        assert_ne!(s & RXD_STAT_DD, 0, "only a done slot is taken");
        let eop = s & RXD_STAT_EOP != 0;
        let whole = eop && !self.piecing && s & RXDEXT_ERR_FRAME_ERR_MASK == 0;
        let len = u16::from(whole && n != 0 && n as usize <= MAX_ETHERNET_FRAME) * n;
        self.piecing = !eop;
        self.dropped = self.dropped.saturating_add(u32::from(len == 0));
        let now = mem.rx[idx as usize];
        let own = RX_BUF_PHYS + u64::from(idx) * RX_BUFFER_LEN as u64;
        assert_eq!((now.buffer_addr, now.staterr, now.length, now.vlan), (own, 0, 0, 0));
        self.seen[idx as usize] = now;
        self.head = (self.head + 1) % N as u16;
        len
    }
}
