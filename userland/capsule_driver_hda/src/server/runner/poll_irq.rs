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

//! The stream interrupt: waited for briefly each pass, the periods the
//! controller finished refilled, and the tone's end reported.

use nonos_libc::{mk_irq_ack, slice::bytes::debug_line, slice::into::irq_wait_into};

use super::refill::{refill, Refill};
use crate::audio::PcmQueue;
use crate::constants::{SDSTS_BCIS, SD_STS};
use crate::setup::Driver;

const PLAY_DONE: &str = "[HDA] play-complete\n";
const IRQ_WAIT_MS: u64 = 50;

pub(super) fn poll_irq(
    driver: &Driver,
    last: &mut u64,
    played: &mut bool,
    q: &mut PcmQueue,
    rf: &mut Refill,
    running: bool,
) {
    let mut seq = *last;
    if irq_wait_into(driver.handles.irq_grant_id(), *last, IRQ_WAIT_MS, &mut seq) >= 0
        && seq != *last
    {
        *last = seq;
        let _ = mk_irq_ack(driver.handles.irq_grant_id());
    }
    check_completion(driver, played, q, rf, running);
}

fn check_completion(
    driver: &Driver,
    played: &mut bool,
    q: &mut PcmQueue,
    rf: &mut Refill,
    running: bool,
) {
    // SAFETY: `stream_off` is a stream descriptor from the layout, inside the
    // window (`crate::regs`), and SD_STS a byte register of it.
    let sts = unsafe { driver.regs.r8(driver.stream_off + SD_STS) };
    if sts & SDSTS_BCIS != 0 {
        // SAFETY: SD_STS of the same stream descriptor; BCIS is write-one-to-clear,
        // so only that bit changes.
        unsafe { driver.regs.w8(driver.stream_off + SD_STS, SDSTS_BCIS) };
        if running {
            refill(driver, q, rf);
        } else if !*played {
            *played = true;
            debug_line(PLAY_DONE.as_ref());
        }
    }
}
