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
//! The driver's half of a sleep on an 82574: `suspend` leaves it stopped,
//! reset and off the bus with every grant kept, and `resume` puts it back on
//! the air from a Command word a sleep cleared, a hundred times over, each
//! time mastering only once the part is reset and its rings named, after
//! which it still sends.

use nonos_libc::{command, entropy, given_back, seen, set_command, watch};
use nonos_libc::{MK_PCI_CMD_BUS_MASTER as MASTER, MK_PCI_CMD_MEMORY_SPACE as MEMORY};

use super::bus_master_tests::{claimed, up};
use super::order::bus_master_after_reset_and_rings;
use super::probe::{probe, resets};
use crate::constants::queue::RX_DESC_COUNT;
use crate::constants::regs::{REG_RCTL, REG_RDBAL, REG_RDT, REG_TCTL};
use crate::constants::rxtx::{RCTL_EN, TCTL_EN};
use crate::init::{resume, suspend};
use crate::model::memory::{Memory, RX_RING_PHYS};
use crate::setup::Driver;

/// RDBAL, RDT, RCTL and TCTL as the part holds them.
fn rings_and_units(d: &Driver) -> (u32, u32, u32, u32) {
    // SAFETY: RDBAL, RDT, RCTL and TCTL lie inside the window.
    unsafe {
        let r = |o| d.regs.r32(o);
        (r(REG_RDBAL), r(REG_RDT), r(REG_RCTL) & RCTL_EN, r(REG_TCTL) & TCTL_EN)
    }
}

#[test]
fn a_suspended_part_is_stopped_reset_and_off_the_bus_with_its_grants_kept() {
    let _turn = entropy(true);
    let (bar, part) = claimed();
    let mut mem = Memory::new();
    let d = up(&bar, &mut mem).expect("brought up");
    let (done, gone) = (resets(&part.how), given_back().len());
    assert_eq!(suspend(&d), Ok(()));
    assert_eq!(resets(&part.how), done + 1, "the part was reset");
    let (_, _, rx, tx) = rings_and_units(&d);
    assert_eq!((rx, tx), (0, 0), "both units off");
    assert_eq!(command() & (MEMORY | MASTER), MEMORY, "off the bus, BAR0 still answering");
    assert_eq!(given_back().len(), gone, "no grant went back");
}

#[test]
fn a_hundred_sleeps_each_come_back_on_the_air_and_the_part_still_sends() {
    let _turn = entropy(true);
    let (bar, part) = claimed();
    let mut mem = Memory::new();
    let mut d = up(&bar, &mut mem).expect("brought up");
    for n in 0..100 {
        assert_eq!(suspend(&d), Ok(()), "sleep {n}");
        // The sleep: the part lost its Command word.
        set_command(0);
        let done = resets(&part.how);
        watch(probe(&bar, &part.how));
        assert_eq!(resume(&mut d), Ok(()), "wake {n}");
        bus_master_after_reset_and_rings(&seen(), resets(&part.how));
        assert_eq!(resets(&part.how), done + 1, "wake {n} reset the part");
        assert_eq!(command() & (MEMORY | MASTER), MEMORY | MASTER, "wake {n} back on the bus");
        let want = (RX_RING_PHYS as u32, RX_DESC_COUNT as u32 - 1, RCTL_EN, TCTL_EN);
        assert_eq!(rings_and_units(&d), want, "wake {n} named its rings, both units on");
    }
    assert_eq!((d.tx.tail, d.tx.clean, d.rx.head), (0, 0, 0));
    d.tx.post(60);
    assert_eq!(d.tx.tail, 1, "a frame went on the ring after the last wake");
}
