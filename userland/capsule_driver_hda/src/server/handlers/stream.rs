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

//! OP_STREAM_START and OP_STREAM_STOP: the stream started from a silent
//! ring with its outputs open, or stopped with them closed.

use core::ptr::write_volatile;

use super::restart::restart;
use crate::audio::PcmQueue;
use crate::controller::codec::program::set_outputs;
use crate::controller::dma_sync::flush;
use crate::controller::stream_run;
use crate::protocol::{Request, E_INVAL, E_OK};
use crate::server::error::reply_with_status;
use crate::setup::Driver;

pub fn handle_stream_start(driver: &mut Driver, req: &Request, tx: &mut [u8], running: &mut bool) {
    let status = if start(driver, running) { E_OK } else { E_INVAL };
    reply_with_status(tx, req, status);
}

/// The stream started from a silent ring with its outputs open; nothing
/// when it already runs. False, the engine stopped and the outputs closed
/// again, when it would not start.
pub fn start(driver: &mut Driver, running: &mut bool) -> bool {
    if !*running {
        silence(driver);
        if !restart(driver) || !open(driver, true) {
            stream_run::stop(driver.regs, driver.stream_off);
            let _ = open(driver, false);
            return false;
        }
        *running = true;
    }
    true
}

pub fn handle_stream_stop(
    driver: &mut Driver,
    req: &Request,
    tx: &mut [u8],
    q: &mut PcmQueue,
    running: &mut bool,
) {
    stop(driver, q, running);
    reply_with_status(tx, req, E_OK);
}

/// The stream stopped, its outputs closed and its queue emptied; nothing
/// when it was not running.
pub fn stop(driver: &mut Driver, q: &mut PcmQueue, running: &mut bool) {
    if *running {
        stream_run::stop(driver.regs, driver.stream_off);
        let _ = open(driver, false);
        q.clear();
        *running = false;
    }
}

/// Open the codec's output amps for a stream that now runs, or close them
/// behind one that stopped. Outputs are closed whenever nothing plays, so a
/// stopped engine or a stale ring can never be heard.
pub(super) fn open(driver: &mut Driver, on: bool) -> bool {
    set_outputs(&mut driver.link, &driver.codec, &driver.plan, on).is_ok()
}

fn silence(driver: &Driver) {
    let dst = driver.sample.user_va as *mut u8;
    let cap = driver.sample.length as usize;
    let mut i = 0usize;
    while i < cap {
        // SAFETY: `i` < `length`, the bytes the broker mapped at `user_va`
        // for the sample grant, this capsule's alone.
        unsafe { write_volatile(dst.add(i), 0u8) };
        i += 1;
    }
    flush(driver.sample.user_va, driver.sample.length);
}
