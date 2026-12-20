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
//! and unable to master the bus, with every grant still held, and `resume`
//! brings it back on the air from whatever state a sleep left it in.
//! Releasing the device suspends it and the transmit watchdog resumes a hung
//! part, so both run in every build; a suspend runs the same pair.

use crate::regs::Regs;
use crate::setup::{command, Driver};

use super::{reset, stand_down, start};

/// Best-effort as a teardown is: a part whose master will not stop is not
/// reset (that is the hang the master stop exists for), but Bus Master goes
/// off all the same, and the first failure is reported.
pub fn suspend(regs: &Regs, device_id: u64, epoch: u64) -> Result<(), &'static str> {
    stand_down::run(regs);
    let reset = reset::run(regs);
    command(device_id, epoch, false)?;
    reset
}

pub fn resume(d: &mut Driver) -> Result<(), &'static str> {
    // Memory Space before any register is touched, Bus Master off until the
    // rings are named again: a sleep can leave the Command word cleared, and
    // a part coming back must not master while its rings are stale.
    command(d.device_id, d.claim_epoch, false)?;
    stand_down::run(&d.regs);
    reset::run(&d.regs)?;
    d.rx.head = 0;
    d.tx.tail = 0;
    d.tx.clean = 0;
    start::run(d)
}
