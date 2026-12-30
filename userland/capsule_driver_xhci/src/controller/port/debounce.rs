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

//! Connection debounce: the connect status held for 100 ms before a port is
//! used, on the clock, not on the count of the samples taken. A driver kept
//! off the CPU sleeps far past each step; counted in steps, the 1.5 s ran
//! out before four samples were taken, and a device connected throughout
//! was answered as no device (E_NODEV), its stick never bound.

use nonos_libc::mk_idle_ms;

use crate::constants::PORTSC_CCS;
use crate::error::{XhciError, XhciResult};
use crate::regs::op::{controller_failed, portsc_read};

/// Connection debounce (USB 2.0 TATTDB; the steps as observed, unverified):
/// the connect status must hold for 100 ms, sampled every 25 ms, within
/// 1.5 s.
pub(crate) const DEBOUNCE_STABLE_MS: u64 = 100;
pub(crate) const DEBOUNCE_STEP_MS: u64 = 25;
pub(crate) const DEBOUNCE_TIMEOUT_MS: u64 = 1_500;

/// Wait for the connect status to hold for `DEBOUNCE_STABLE_MS`. A port
/// that keeps bouncing past the timeout, or that ends disconnected, has no
/// device to address. A failed controller ends the wait at once: one gone
/// from the bus reads all ones, a connect that holds.
pub(super) fn debounce(op_base: u64, port: u8) -> XhciResult<u32> {
    settle(
        || portsc_read(op_base, port),
        || u64::try_from(nonos_libc::mk_uptime_ms()).unwrap_or(0),
        |ms| {
            let _ = mk_idle_ms(ms);
        },
        || controller_failed(op_base),
    )
}

/// The debounce on `read` (PORTSC), `now` (uptime ms), `nap` (a sleep) and
/// `failed` (the controller halted on an error). Each step samples after
/// its sleep and judges that sample before the deadline, so a late wake is
/// looked at once more: the status held when no change was seen across
/// `DEBOUNCE_STABLE_MS` of the clock. Pure, so the proofs run it on a host
/// that sleeps far past every step.
pub(crate) fn settle(
    mut read: impl FnMut() -> u32,
    mut now: impl FnMut() -> u64,
    mut nap: impl FnMut(u64),
    mut failed: impl FnMut() -> bool,
) -> XhciResult<u32> {
    let start = now();
    let mut last = read();
    let mut since = start;
    loop {
        if failed() {
            return Err(XhciError::ControllerDead);
        }
        nap(DEBOUNCE_STEP_MS);
        let status = read();
        let at = now();
        if (status ^ last) & PORTSC_CCS != 0 {
            since = at;
        }
        last = status;
        if at.saturating_sub(since) >= DEBOUNCE_STABLE_MS {
            if status & PORTSC_CCS == 0 {
                return Err(XhciError::NoDeviceOnPort);
            }
            return Ok(status);
        }
        if at.saturating_sub(start) >= DEBOUNCE_TIMEOUT_MS {
            return Err(XhciError::NoDeviceOnPort);
        }
    }
}
