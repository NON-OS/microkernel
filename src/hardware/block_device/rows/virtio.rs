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

//! virtio-blk: one row for every instance (virtio_blk_capsule/instances.rs),
//! the backend key naming which.

use core::sync::atomic::AtomicU64;

use super::super::disk::Disk;
use super::super::map_virtio::map_virtio_error;
use crate::hardware::virtio_blk_capsule as c;
use c::instances::{instance, MAX};

static SAID: [AtomicU64; MAX] =
    [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];

fn shown(k: u32) -> &'static str {
    instance(k as usize).map_or("virtio-blk", |i| i.shown)
}

pub(in super::super) static VIRTIO_BLK: Disk = Disk {
    shown,
    announced: shown,
    capacity: |k| c::capacity(k as usize).map_err(map_virtio_error),
    read: |k, lba, out| c::read_blocks(k as usize, lba, out).map_err(map_virtio_error),
    write: |k, lba, data| c::write_blocks(k as usize, lba, data).map_err(map_virtio_error),
    flush: |k| c::flush(k as usize).map_err(map_virtio_error),
    fits: |_| true,
    said: |k| SAID.get(k as usize).unwrap_or(&SAID[0]),
    copy_answers: false,
    by_table: || false,
    report: None,
    lent: None,
};
