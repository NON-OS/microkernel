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

//! The driver's half of a sleep: `suspend` leaves the part stopped, reset
//! and off the bus with every grant kept, and `resume` puts it back on the
//! air from a Command word a sleep cleared, a hundred times over, each time
//! mastering only once the part is reset and its rings named, after which
//! it still sends.

use std::sync::atomic::Ordering::SeqCst;

use nonos_libc::{command, entropy, given_back, seen, set_command};
use nonos_libc::{MK_PCI_CMD_BUS_MASTER as MASTER, MK_PCI_CMD_MEMORY_SPACE as MEMORY};

use super::bus_master_tests::claimed;
use super::memory::{Memory, RX_RING_PHYS};
use super::order::bus_master_after_reset_and_rings;
use crate::constants::regs::{REG_RCTL, REG_RDBAL, REG_RXDCTL, REG_TCTL, REG_TXDCTL};
use crate::constants::rx_bits::{RCTL_EN, RXDCTL_QUEUE_ENABLE};
use crate::constants::tx_bits::{TCTL_EN, TXDCTL_QUEUE_ENABLE};
use crate::init::{finish, resume, suspend};
use crate::regs::Regs;

/// RCTL, TCTL, RXDCTL and TXDCTL as the part holds them.
fn engines(regs: &Regs) -> [u32; 4] {
    // SAFETY: the window covers both engines and both queue blocks.
    unsafe {
        [
            regs.r32(REG_RCTL) & RCTL_EN,
            regs.r32(REG_TCTL) & TCTL_EN,
            regs.r32(REG_RXDCTL) & RXDCTL_QUEUE_ENABLE,
            regs.r32(REG_TXDCTL) & TXDCTL_QUEUE_ENABLE,
        ]
    }
}

#[test]
fn a_suspended_part_is_stopped_reset_and_off_the_bus_with_its_grants_kept() {
    let _turn = entropy(true);
    let (bar, _part, resets) = claimed(|_| {});
    let mut mem = Memory::new();
    let d = finish(mem.driver(&bar)).expect("brought up");
    let (done, gone) = (resets.load(SeqCst), given_back().len());
    assert_eq!(suspend(&d.regs, d.device_id, d.claim_epoch), Ok(()));
    assert_eq!(resets.load(SeqCst), done + 1, "the part was reset");
    assert_eq!(engines(&d.regs), [0; 4], "both engines and both queues off");
    assert_eq!(command() & (MEMORY | MASTER), MEMORY, "off the bus, BAR0 still answering");
    assert_eq!(given_back().len(), gone, "no grant went back");
}

#[test]
fn a_hundred_sleeps_each_come_back_on_the_air_and_the_part_still_sends() {
    let _turn = entropy(true);
    let (bar, _part, resets) = claimed(|_| {});
    let mut mem = Memory::new();
    let mut d = finish(mem.driver(&bar)).expect("brought up");
    for n in 0..100 {
        assert_eq!(suspend(&d.regs, d.device_id, d.claim_epoch), Ok(()), "sleep {n}");
        // The sleep: the part lost its Command word.
        set_command(0);
        let (mark, done) = (seen().len(), resets.load(SeqCst));
        assert_eq!(resume(&mut d), Ok(()), "wake {n}");
        bus_master_after_reset_and_rings(&seen()[mark..], resets.load(SeqCst));
        assert_eq!(resets.load(SeqCst), done + 1, "wake {n} reset the part");
        assert_eq!(command() & (MEMORY | MASTER), MEMORY | MASTER, "wake {n} back on the bus");
        // SAFETY: the window covers the receive queue block.
        let rdbal = unsafe { d.regs.r32(REG_RDBAL) };
        assert_eq!(rdbal, RX_RING_PHYS as u32, "wake {n} named its ring");
        assert_eq!(engines(&d.regs)[2..], [RXDCTL_QUEUE_ENABLE, TXDCTL_QUEUE_ENABLE]);
    }
    assert_eq!((d.tx.tail, d.tx.clean, d.rx.head), (0, 0, 0));
    d.tx.post(60);
    assert_eq!(d.tx.tail, 1, "a frame went on the ring after the last wake");
}
