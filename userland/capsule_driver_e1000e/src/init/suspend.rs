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
//! The driver's half of a sleep. `suspend` leaves the part as a teardown
//! does, its DMA stopped (the I219 flush on this driver's own rings), Bus
//! Master off and reset, but keeps every grant. `resume` brings it back on
//! the air from whatever state a sleep left it in. Release suspends and the
//! transmit watchdog resumes a hung part, so both run in every build; a
//! suspend runs the same pair.

use crate::setup::{command, Driver};

use super::{quiesce, reset, reset_part, start};

/// Best-effort as a teardown is: Bus Master goes off and the reset runs
/// whatever the quiesce found, and the first failure is reported.
pub fn suspend(d: &Driver) -> Result<(), &'static str> {
    quiesce::run(d);
    let off = command(d.device_id, d.claim_epoch, false);
    reset::run(&d.regs, d.family)?;
    off
}

pub fn resume(d: &mut Driver) -> Result<(), &'static str> {
    // Memory Space before the quiesce touches a register: a sleep can leave
    // the Command word cleared, and the master-disable wait would read
    // all-ones until its bound. Bus Master stays off until `start`.
    command(d.device_id, d.claim_epoch, false)?;
    reset_part::run(d)?;
    d.rx.head = 0;
    d.tx.tail = 0;
    d.tx.clean = 0;
    start::run(d)
}
