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

//! `order`: every disk the block layer has, USB mass storage, NVMe, AHCI,
//! the block-wire units, then each virtio-blk instance, for the data drive
//! pass (data_drive/serial.rs). The boot disk walk does not read it: it
//! asks driver by driver (boot_groups.rs), in the same order.

use super::backend::Backend;
use super::rows::{AHCI, NVME, USB_MSC, VIRTIO_BLK};

/// Every disk, in this order.
pub(super) fn order() -> impl Iterator<Item = Backend> {
    let row = |disk| Backend::of(disk, 0);
    [&USB_MSC, &NVME, &AHCI]
        .map(row)
        .into_iter()
        .chain(super::wire::rows())
        .chain([row(&VIRTIO_BLK)])
        .chain(virtio_after_first().map(|k| Backend::of(&VIRTIO_BLK, k)))
}

/// The keys of the virtio-blk instances started after the first.
fn virtio_after_first() -> impl Iterator<Item = u32> {
    let started = crate::hardware::virtio_blk_capsule::started();
    (1..started).filter_map(|k| u32::try_from(k).ok())
}
