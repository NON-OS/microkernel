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

//! virtio-blk (driver.virtio_blk0).

use core::sync::atomic::AtomicU64;

use super::super::disk::Disk;
use super::super::map_virtio::map_virtio_error;
use crate::hardware::virtio_blk_capsule as c;

static SAID: AtomicU64 = AtomicU64::new(0);

pub(in super::super) static VIRTIO_BLK: Disk = Disk {
    shown: |_| "virtio-blk (driver.virtio_blk0)",
    announced: |_| "virtio-blk (driver.virtio_blk0)",
    capacity: |_| c::capacity().map_err(map_virtio_error),
    read: |_, lba, out| c::read_blocks(lba, out).map_err(map_virtio_error),
    write: |_, lba, data| c::write_blocks(lba, data).map_err(map_virtio_error),
    flush: |_| c::flush().map_err(map_virtio_error),
    fits: |_| true,
    said: |_| &SAID,
    copy_answers: false,
    report: None,
    lent: None,
};
