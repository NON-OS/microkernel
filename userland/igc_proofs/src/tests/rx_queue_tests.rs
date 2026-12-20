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

//! igc_configure_rx_ring for queue 0 at 0xC000: SRRCTL for one advanced
//! buffer of 2 KiB, every descriptor in read format, and slots handed to the
//! part only once the enable reads back.
//!
//! An enable that never reads back, or reads back late, is in
//! queue_enable_tests, where the part acts on the driver's looks at the
//! clock, between its write and its first read.

use crate::constants::queue::{RX_BUFFER_LEN, RX_DESC_COUNT, RX_RING_BYTES};
use crate::constants::regs::*;
use crate::init::rx_queue::{enable, program};
use crate::queue::layout::RxDesc;

use super::memory::{Memory, RX_BUF_PHYS};
use super::model::{regs, window};

const RING: u64 = 0x0000_0002_0000_8000;

#[test]
fn queue_zero_is_programmed_for_one_advanced_buffer_then_filled() {
    let bar = window();
    let mut mem = Memory::new();
    mem.rx[5] = RxDesc { buffer_addr: 0, staterr: 3, length: 9, vlan: 9 };
    bar.present32(REG_SRRCTL, 0x8000_0000 | 0x0E00_3F7F);
    program(&regs(&bar), &mem.rx_ring(), RING);
    assert_eq!(bar.wrote32(0xC028), 0, "the queue stays off until Bus Master is on");
    assert_eq!(enable(&regs(&bar)), Ok(()));
    assert_eq!(bar.wrote32(0xC000), 0x0000_8000, "RDBAL");
    assert_eq!(bar.wrote32(0xC004), 0x0000_0002, "RDBAH");
    assert_eq!(bar.wrote32(0xC008), RX_RING_BYTES as u32, "RDLEN");
    assert_eq!(bar.wrote32(REG_RDH), 0);
    let srrctl = bar.wrote32(0xC00C);
    assert_eq!(srrctl & 0x7F, 2, "BSIZEPKT 2 KiB");
    assert_eq!((srrctl >> 8) & 0x3F, 4, "BSIZEHDR 256 bytes");
    assert_eq!((srrctl >> 25) & 0x7, 1, "DESCTYPE advanced one buffer");
    assert_eq!(srrctl & 0x8000_0000, 0x8000_0000, "other bits as the part had them");
    let rxdctl = bar.wrote32(0xC028);
    assert_eq!(rxdctl, 8 | (8 << 8) | (1 << 16) | (1 << 25));
    assert_eq!(bar.wrote32(0xC018), RX_DESC_COUNT as u32 - 1, "RDT: all but one slot");
    for (i, d) in mem.rx.iter().enumerate() {
        assert_eq!(d.buffer_addr, RX_BUF_PHYS + (i * RX_BUFFER_LEN) as u64);
        assert_eq!((d.staterr, d.length, d.vlan), (0, 0, 0), "hdr_addr zero");
    }
}
