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

//! One bring-up attempt: the device found and claimed, its registers and
//! transport, the queues and their DMA, each stage logged.

use nonos_libc::mk_device_release;

use super::driver::Driver;
use super::stage::stage;
use super::{claim, legacy, modern};
use crate::discover::{nth_virtio_net, Found};
use crate::transport;

/// One bring-up attempt. A failed one holds nothing afterwards.
pub fn run() -> Result<Driver, &'static str> {
    stage("[net-setup] find");
    let (dev, claim_epoch) = first_granted()?;
    let attempt = claimed(dev, claim_epoch);
    if attempt.is_err() {
        /*
         * Whichever step failed, the claim goes, and every MMIO, PIO and
         * DMA grant with it: the broker stops bus mastering first and only
         * then tears the grants down, so the next attempt can claim afresh.
         * A step that released on its own makes this answer "not claimed".
         */
        let _ = mk_device_release(dev.device_id);
    }
    attempt
}

fn claimed(dev: Found, claim_epoch: u64) -> Result<Driver, &'static str> {
    stage("[net-setup] transport");
    match transport::probe(&dev, claim_epoch)? {
        Some(caps) => modern::run(dev, claim_epoch, &caps),
        None => legacy::run(dev, claim_epoch),
    }
}

/// The first virtio-net function, in the broker's order, whose claim the
/// kernel grants this driver: its scope row admits only its own card, so a
/// refusal means the card is another driver's, and the next one is tried.
fn first_granted() -> Result<(Found, u64), &'static str> {
    stage("[net-setup] claim");
    let mut refused = "no virtio-net device";
    for index in 0.. {
        let Some(dev) = nth_virtio_net(index) else { return Err(refused) };
        match claim::claim(dev.device_id) {
            Ok(epoch) => return Ok((dev, epoch)),
            Err(why) => refused = why,
        }
    }
    Err(refused)
}
