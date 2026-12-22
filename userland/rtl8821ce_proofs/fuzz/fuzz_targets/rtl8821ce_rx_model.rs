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

//! The card, ring and buffers rtl8821ce_rx runs over, and the documented
//! reading of one slot it holds the driver to.

use super::*;

pub struct Card(pub u32);

impl Mmio for Card {
    fn read8(&self, _: usize) -> u8 {
        0
    }
    fn write8(&self, _: usize, _: u8) {}
    fn read16(&self, _: usize) -> u16 {
        0
    }
    fn write16(&self, _: usize, _: u16) {}
    fn read32(&self, off: usize) -> u32 {
        if off == REG_RXBD_IDX_MPDUQ {
            self.0 << TRX_BD_HW_IDX_SHIFT
        } else {
            0
        }
    }
    fn write32(&self, _: usize, _: u32) {}
}

pub struct Ring(pub RefCell<Vec<u8>>);

impl DmaMem for Ring {
    fn capacity(&self) -> usize {
        self.0.borrow().len()
    }
    fn device_addr(&self) -> u64 {
        0x9000_0000
    }
    fn write_bytes(&self, at: usize, src: &[u8]) {
        self.0.borrow_mut()[at..at + src.len()].copy_from_slice(src);
    }
}

pub struct Buffers(pub Vec<u8>);

impl RxBuffers for Buffers {
    fn bytes(&self) -> &[u8] {
        &self.0
    }
    fn device_addr(&self) -> u64 {
        DEV
    }
    fn clear(&mut self, at: usize, len: usize) {
        let end = at.saturating_add(len).min(self.0.len());
        self.0[at.min(end)..end].fill(0);
    }
}

/// What the documented reading of slot `slot` hands on, and whether it drops
/// the slot for a CRC or ICV error.
pub fn model(orig: &[u8], slot: u32, room: usize) -> (Option<Vec<u8>>, bool) {
    let base = RxState::buffer_offset(slot);
    let bytes = &orig[base..base + RX_BUF_STRIDE];
    let Some(i) = parse(bytes) else { return (None, false) };
    if i.deliverable() && i.total_len() <= bytes.len() && i.pkt_len <= room {
        return (Some(bytes[i.frame_offset()..i.total_len()].to_vec()), false);
    }
    (None, i.crc_err || i.icv_err)
}
