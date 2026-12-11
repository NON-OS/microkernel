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

//! The boot that proves a device DMA outside its map is refused and
//! recorded. After the first good fill, one request is posted at
//! ESCAPE_IOVA. With the IOMMU confining the device, the write faults: the
//! kernel prints `[VT-D] IOMMU fault write` (or `[AMD-VI] IOMMU event
//! write`) for this device at that address, counts it, and blocks the
//! device. No completion arrives here. A completion is the escape.
#![cfg(feature = "dma-escape-probe")]

use nonos_libc::slice::bytes::debug_line;
use nonos_libc::{mk_exit, EXIT_GAVE_UP};

use crate::clock::expired_after;
use crate::constants::FILL_MS;
use crate::queue::escape::ESCAPE_IOVA;
use crate::setup::Driver;

const POSTED: &[u8] =
    b"[ATTACK-DMA] driver.virtio_rng posts a device write at iova 0x1000, outside every grant\n";
const REFUSED: &[u8] =
    b"[ATTACK-DMA] dma-escape refused: no completion for the write outside the map\n";
const ESCAPED: &[u8] =
    b"[ATTACK-DMA] dma-escape ESCAPED: the device completed a write outside the map\n";

/// Never returns: it ends the capsule with EXIT_GAVE_UP. Typed `()` so the
/// serve loop after it in `_start` stays compiled and checked.
pub fn run(driver: &mut Driver) {
    let _ = debug_line(POSTED);
    if driver.queue.post_outside(ESCAPE_IOVA).is_ok() {
        driver.transport.notify(0);
    }
    let mut expired = expired_after(FILL_MS);
    let mut done = None;
    while done.is_none() && !expired() {
        done = driver.queue.completion();
    }
    let _ = debug_line(if matches!(done, Some(Ok(_))) { ESCAPED } else { REFUSED });
    // Reset and released before the exit, so the device holds no request
    // and no grant once the capsule is gone.
    let _ = driver.quiesce();
    mk_exit(EXIT_GAVE_UP);
}
