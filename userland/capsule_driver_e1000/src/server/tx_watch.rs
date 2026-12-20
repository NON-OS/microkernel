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

//! The transmit watchdog. A frame is answered once it is queued, so a
//! transmitter that stops completing shows only as a ring that stays full
//! and every later send answered E_AGAIN; a driver is not respawned, so that
//! would last until reboot. Frames held while the link is down are not a
//! hang (the part sends them when it returns), so the clock runs only while
//! the link is up, frames are in flight, and none completes.

use nonos_libc::Deadline;

use crate::constants::queue::TX_HANG_MS;
use crate::constants::regs::REG_STATUS;
use crate::constants::status::STATUS_LU;
use crate::init::resume;
use crate::report;
use crate::setup::Driver;

/// After a `reclaim`, told whether it moved `clean`. True when the part was
/// found hung and reset; the line it logs names how that went.
pub fn check(d: &mut Driver, advanced: bool) -> bool {
    let in_flight = d.tx.clean != d.tx.tail;
    // The link is read last, so a send that settles it otherwise pays no
    // register read for it.
    // SAFETY: `d.regs` carries the broker MmioMap base for BAR0; STATUS is a
    // 32-bit aligned offset in it.
    let link_up = || unsafe { d.regs.r32(REG_STATUS) } & STATUS_LU != 0;
    if advanced || !in_flight || !link_up() {
        d.tx_watch = Deadline::after_ms(TX_HANG_MS);
        return false;
    }
    if !d.tx_watch.expired() {
        return false;
    }
    // A hung part is put right as a sleep's wake would: stopped, reset and
    // started again on the grants it has.
    report::tx_hang(resume(d));
    d.tx_watch = Deadline::after_ms(TX_HANG_MS);
    true
}
