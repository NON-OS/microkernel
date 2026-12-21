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

//! Finding a virtio-net device: the first, or the nth, among the broker's
//! device records, with its register BAR.

use nonos_libc::{slice::broker::device_list, DeviceRecord};

use super::bars::bars;
use super::constants::MAX_DEVICES;
use super::first_register_bar::first_register_bar;
use super::found::Found;
use super::is_match::is_match;

/// The first virtio-net function the broker lists, for whether there is one.
pub fn find_virtio_net() -> Option<Found> {
    nth_virtio_net(0)
}

/*
 * A lab build runs this driver twice: the uplink and those of the lab card, each
 * scoped by the kernel to its own function (the lab card at the location the
 * kernel was built with, the uplink anywhere else). Neither knows which is
 * which, and neither has to: each tries the functions in the broker order
 * and keeps the first one its claim is granted for (setup/sequence.rs).
 */

/// The `index`th usable virtio-net function in the list of the broker.
pub fn nth_virtio_net(index: usize) -> Option<Found> {
    let mut buf = [DeviceRecord::empty(); MAX_DEVICES];
    let n = device_list(0, &mut buf[..MAX_DEVICES as usize]);
    if n <= 0 {
        return None;
    }
    let count = core::cmp::min(n as usize, MAX_DEVICES);
    let mut seen = 0usize;
    for r in &buf[..count] {
        /*
         * Match on identity and a usable register BAR only. Legacy INTx
         * routing (irq_pin / irq_line) is not required: q35 firmware often
         * leaves irq_line at 0xFF, and the driver binds no interrupt at all
         * (see `setup::irq`). Filtering on those fields here once discarded
         * usable NICs, which left setup looping forever on q35.
         */
        if !is_match(r) {
            continue;
        }
        let Some((idx, kind, size)) = first_register_bar(r) else { continue };
        if seen < index {
            seen += 1;
            continue;
        }
        return Some(Found {
            device_id: r.device_id,
            register_bar: idx,
            register_kind: kind,
            register_size: size,
            bars: bars(r),
        });
    }
    None
}
