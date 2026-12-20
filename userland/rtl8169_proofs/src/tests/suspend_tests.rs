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
//! mastering only once the part is reset and its rings named.

use std::sync::{atomic::AtomicU32, atomic::Ordering::SeqCst, Arc};

use nonos_libc::{command, entropy, given_back, seen, set_command, watch};
use nonos_libc::{MK_PCI_CMD_BUS_MASTER as MASTER, MK_PCI_CMD_MEMORY_SPACE as MEMORY};

use super::memory::{Memory, RX_DESC_DA};
use super::model::{live, window};
use super::order::bus_master_after_reset_and_rings;
use super::probe::{counting, probe};
use crate::constants::regs::{REG_CMD, REG_RXDESC_ADDR_LO};
use crate::init::{finish, resume, suspend};
use crate::setup::Driver;

/// RxDescAddr, and the receive and transmit enable bits of ChipCmd.
fn rings_and_engines(d: &Driver) -> (u32, u8) {
    // SAFETY: RxDescAddr and ChipCmd lie inside the window.
    unsafe { (d.regs.r32(REG_RXDESC_ADDR_LO), d.regs.r8(REG_CMD) & 0x0C) }
}

#[test]
fn a_suspended_part_is_stopped_reset_and_off_the_bus_with_its_grants_kept() {
    let (_turn, resets) = (entropy(true), Arc::new(AtomicU32::new(0)));
    let bar = window();
    let _part = live(&bar, counting(&resets));
    set_command(MEMORY);
    let mut mem = Memory::new();
    let d = finish(mem.driver(&bar)).expect("brought up");
    let (done, gone) = (resets.load(SeqCst), given_back().len());
    assert_eq!(suspend(&d.regs, d.device_id, d.claim_epoch, d.chip.ver), Ok(()));
    assert_eq!(resets.load(SeqCst), done + 1, "the part was reset");
    assert_eq!(rings_and_engines(&d).1, 0, "both engines off");
    assert_eq!(command() & (MEMORY | MASTER), MEMORY, "off the bus, BAR still answering");
    assert_eq!(given_back().len(), gone, "no grant went back");
}

#[test]
fn a_hundred_sleeps_each_come_back_on_the_air() {
    let (_turn, resets) = (entropy(true), Arc::new(AtomicU32::new(0)));
    let bar = window();
    let _part = live(&bar, counting(&resets));
    set_command(MEMORY);
    let mut mem = Memory::new();
    let mut d = finish(mem.driver(&bar)).expect("brought up");
    for n in 0..100 {
        let ver = d.chip.ver;
        assert_eq!(suspend(&d.regs, d.device_id, d.claim_epoch, ver), Ok(()), "sleep {n}");
        // The sleep: the part lost its Command word.
        set_command(0);
        let done = resets.load(SeqCst);
        watch(probe(&bar, &resets));
        assert_eq!(resume(&mut d), Ok(()), "wake {n}");
        bus_master_after_reset_and_rings(&seen(), resets.load(SeqCst));
        assert_eq!(resets.load(SeqCst), done + 1, "wake {n} reset the part");
        assert_eq!(command() & (MEMORY | MASTER), MEMORY | MASTER, "wake {n} back on the bus");
        assert_eq!(rings_and_engines(&d), (RX_DESC_DA as u32, 0x0C), "wake {n} rings, engines on");
    }
    assert_eq!((d.tx.cur, d.rx.cur), (0, 0));
}
