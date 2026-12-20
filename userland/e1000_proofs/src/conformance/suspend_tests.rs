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
//! The driver's half of a sleep against a part that resets: `suspend`
//! leaves it stopped, reset and off the bus with every grant kept, and
//! `resume` puts it back on the air from a Command word a sleep cleared,
//! a hundred times over, each time mastering only once the part is reset
//! and its rings named, after which it still sends.

use nonos_libc::{command, entropy, given_back, seen, set_command, watch};
use nonos_libc::{MK_PCI_CMD_BUS_MASTER as MASTER, MK_PCI_CMD_MEMORY_SPACE as MEMORY};

use super::live::live_part;
use super::memory::{Memory, RX_RING_PHYS};
use super::model::window;
use super::order::bus_master_after_reset_and_rings;
use super::probe::probe;
use crate::constants::queue::RX_DESC_COUNT;
use crate::constants::regs::{REG_RCTL, REG_RDBAL, REG_RDT, REG_TCTL};
use crate::constants::status::{RCTL_EN, TCTL_EN};
use crate::init::{finish, resume, suspend};

#[test]
fn a_suspended_part_is_stopped_reset_and_off_the_bus_with_its_grants_kept() {
    let _turn = entropy(true);
    let bar = window();
    let part = live_part(&bar);
    set_command(MEMORY);
    let mut mem = Memory::new();
    let d = finish(mem.driver(&bar)).expect("brought up");
    let (resets, gone) = (part.resets(), given_back().len());
    assert_eq!(suspend(&d.regs, d.device_id, d.claim_epoch), Ok(()));
    assert_eq!(part.resets(), resets + 1, "the part was reset");
    assert_eq!(bar.wrote32(REG_RCTL) & RCTL_EN, 0, "the receiver is off");
    assert_eq!(bar.wrote32(REG_TCTL) & TCTL_EN, 0, "the transmitter is off");
    assert_eq!(command() & (MEMORY | MASTER), MEMORY, "off the bus, BAR0 still answering");
    assert_eq!(given_back().len(), gone, "no grant went back");
}

#[test]
fn a_hundred_sleeps_each_come_back_on_the_air_and_the_part_still_sends() {
    let _turn = entropy(true);
    let bar = window();
    let part = live_part(&bar);
    set_command(MEMORY);
    let mut mem = Memory::new();
    let mut d = finish(mem.driver(&bar)).expect("brought up");
    for n in 0..100 {
        assert_eq!(suspend(&d.regs, d.device_id, d.claim_epoch), Ok(()), "sleep {n}");
        // The sleep: the part lost its Command word.
        set_command(0);
        let resets = part.resets();
        watch(probe(&bar, &part));
        assert_eq!(resume(&mut d), Ok(()), "wake {n}");
        bus_master_after_reset_and_rings(&seen(), part.resets());
        assert_eq!(part.resets(), resets + 1, "wake {n} reset the part");
        assert_eq!(command() & (MEMORY | MASTER), MEMORY | MASTER, "wake {n} back on the bus");
        assert_eq!(bar.wrote32(REG_RDBAL), RX_RING_PHYS as u32, "wake {n} named its ring");
        assert_eq!(bar.wrote32(REG_RDT), RX_DESC_COUNT as u32 - 1, "wake {n} every slot");
        assert_ne!(bar.wrote32(REG_RCTL) & RCTL_EN, 0, "wake {n} receives");
        assert_ne!(bar.wrote32(REG_TCTL) & TCTL_EN, 0, "wake {n} sends");
    }
    assert_eq!((d.tx.tail, d.tx.clean, d.rx.head), (0, 0, 0));
    d.tx.post(60);
    assert_eq!(d.tx.tail, 1, "a frame went on the ring after the last wake");
}
