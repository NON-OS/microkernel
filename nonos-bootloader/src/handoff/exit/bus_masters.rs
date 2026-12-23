// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Bus mastering off once the firmware has let go of its devices, so an engine
//! a driver of the firmware left armed writes no more memory. Every endpoint is
//! stopped (endpoints.rs), but the display that scans out, which may read
//! through the bit, and an Intel VMD (vmd.rs). Each is read back, and the
//! record of the hand-off lists what stayed on. A driver turns the bit on
//! through its claim. Pure over the reads and writes of configuration space.

use super::dma_record::{list, record, whole_pages};
use super::endpoints::{endpoints, CLASS_DISPLAY, COMMAND};
use super::scanout_owner::scanout_owner;
use super::vmd::is_intel_vmd;
use crate::handoff::types::{DmaHandoff, DMA_REASON_SCANOUT, DMA_REASON_UNSTOPPED};

const BUS_MASTER: u32 = 1 << 2;

/// Stop the endpoints and say what still masters the bus. `fb` is the
/// framebuffer the kernel gets, address and size. Without a display that owns
/// it, each display keeps its bit and is listed, and the range is given only
/// where `lent` says the firmware set that memory apart.
pub fn stop_bus_masters(
    read: &mut impl FnMut(u32) -> u32,
    write: &mut impl FnMut(u32, u32),
    fb: Option<(u64, u64)>,
    lent: impl Fn(u64, u64) -> bool,
    preboot: u8,
) -> DmaHandoff {
    let fb = fb.filter(|f| f.1 != 0);
    let owner = fb.and_then(|f| scanout_owner(read, f));
    let mut rec = record(preboot);
    let scans = |at, class| match (fb, owner) {
        (Some(_), Some(o)) => at == o,
        (Some(_), None) => class == CLASS_DISPLAY,
        (None, _) => false,
    };
    /* First, so that a full record still names the display. */
    if let Some(at) = owner {
        list(&mut rec, at, DMA_REASON_SCANOUT);
    } else {
        endpoints(read, |read, at, class| {
            if scans(at, class) && read(at | COMMAND) & BUS_MASTER != 0 {
                list(&mut rec, at, DMA_REASON_SCANOUT);
            }
        });
    }
    let range = fb.and_then(whole_pages).filter(|r| owner.is_some() || lent(r.0, r.1));
    if let (Some((base, len)), true) = (range, rec.count != 0) {
        (rec.scanout_base, rec.scanout_len) = (base, len);
    }
    endpoints(read, |read, at, class| {
        let command = read(at | COMMAND);
        if command & BUS_MASTER == 0 || scans(at, class) || is_intel_vmd(read(at)) {
            return;
        }
        /* The high half is the status, where a one written clears. */
        write(at | COMMAND, command & 0xFFFF & !BUS_MASTER);
        /* Read back, which also lets what the function posted land. */
        if read(at | COMMAND) & BUS_MASTER != 0 {
            list(&mut rec, at, DMA_REASON_UNSTOPPED);
        }
    });
    rec
}
