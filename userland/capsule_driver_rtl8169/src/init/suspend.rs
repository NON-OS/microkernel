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
//! The driver's half of a sleep: `suspend` leaves the part as a teardown
//! does, both engines stopped, reset and unable to master the bus, but keeps
//! every grant; `resume` brings it back on the air from whatever state a
//! sleep left it in. Release suspends and the transmit watchdog resumes a
//! hung part, so both run in every build; a suspend runs the same pair.

use crate::chip::MacVersion;
use crate::constants::regs::REG_CMD;
use crate::regs::Regs;
use crate::setup::{command, Driver};

use super::{reset, start};

/// Best-effort as a teardown is: the engines stop, the part is reset and
/// Bus Master goes off whatever the reset did, and the first failure is
/// reported.
pub fn suspend(
    regs: &Regs,
    device_id: u64,
    epoch: u64,
    ver: MacVersion,
) -> Result<(), &'static str> {
    // SAFETY: ChipCmd (0x37) lies inside every mapped window, and the driver
    // owns the part.
    unsafe { regs.w8(REG_CMD, 0) };
    let reset = reset::part(regs, ver);
    command(device_id, epoch, false)?;
    reset
}

pub fn resume(driver: &mut Driver) -> Result<(), &'static str> {
    // Memory Space before any register is touched, Bus Master off until the
    // rings are named again: a sleep can leave the Command word cleared, and
    // a part coming back must not master while its rings are stale.
    command(driver.device_id, driver.claim_epoch, false)?;
    reset::part(&driver.regs, driver.chip.ver)?;
    driver.rx.cur = 0;
    driver.tx.cur = 0;
    start::run(driver)
}
