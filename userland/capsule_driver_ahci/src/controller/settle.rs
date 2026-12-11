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

//! Letting the links come up after the spin-up, before the ports are read.
//!
//! Setting PxCMD.SUD starts link initialization on each port, and a real
//! drive can take a moment to finish the out-of-band exchange. A port read in
//! that window shows DET = 1 (device seen, no communication yet). The walk
//! resets every implemented port link itself, so this wait only lets the
//! port list and the serial log show the links as they settle.

use crate::clock::{pause_ms, Deadline, Pace};
use crate::constants::regs::{
    PORT_BASE, PORT_SSTS, PORT_STRIDE, SSTS_DET_DETECTING, SSTS_DET_MASK,
};
use crate::constants::timing::SPIN_UP_SETTLE_MS;
use crate::constants::MAX_PORTS;
use crate::regs::Regs;

/// Long enough for a spun-up port to start its out-of-band exchange.
const FLOOR_MS: u64 = 20;

/// Wait until no implemented port in `pi` is between seeing a device and
/// talking to it, for at least FLOOR_MS and at most SPIN_UP_SETTLE_MS.
pub fn settle_links(regs: Regs, pi: u32, max_ports: u8) {
    pause_ms(FLOOR_MS);
    let limit = Deadline::after_ms(SPIN_UP_SETTLE_MS);
    let pace = Pace::start();
    while any_detecting(regs, pi, max_ports) && !limit.expired() {
        pace.rest();
    }
}

fn any_detecting(regs: Regs, pi: u32, max_ports: u8) -> bool {
    let count = core::cmp::min(max_ports as usize, MAX_PORTS);
    (0..count).filter(|i| pi & (1u32 << i) != 0).any(|i| {
        /*
         * SAFETY: `regs` is the ABAR mapping open() made, still held by its
         * BrokerHandles, and `pi` is masked by ports_in_window(mmio.length)
         * there (setup/open.rs), the whole register block of so port `i`, PxSSTS
         * included, lies inside the mapped window.
         */
        let ssts = unsafe { regs.r32(PORT_BASE + i as u32 * PORT_STRIDE + PORT_SSTS) };
        ssts & SSTS_DET_MASK == SSTS_DET_DETECTING
    })
}
