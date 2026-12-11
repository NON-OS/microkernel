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

//! Which instance this capsule is. The kernel starts one per virtio-blk PCI
//! function in the order the broker lists them and passes each index after the first in
//! argv. Each index has its name and reply endpoint, declared in Capsule.mk
//! and mirrored in the kernel source virtio_blk_capsule/instances.rs. Pure.

use core::sync::atomic::{AtomicUsize, Ordering};

use super::endpoint::KERNEL_REPLY_ENDPOINT;

pub const MAX: usize = 4;
/// The argument that carries the index: `--nonos-blk-instance=1`.
pub const INDEX_ARG: &[u8] = b"--nonos-blk-instance=";

const NAMES: [&str; MAX] =
    ["driver.virtio_blk0", "driver.virtio_blk1", "driver.virtio_blk2", "driver.virtio_blk3"];
/// Slot 8 for the first; 0x1_0000_00F8 (4294967544) on were free.
const REPLIES: [u64; MAX] = [KERNEL_REPLY_ENDPOINT, 0x1_0000_00F8, 0x1_0000_00F9, 0x1_0000_00FA];

static INDEX: AtomicUsize = AtomicUsize::new(0);

/// The index argv names: 0 with no index argument, None for one that is not
/// a number below `MAX`, so a capsule never serves under a name it lacks.
pub fn parse(args: &[u8]) -> Option<usize> {
    let Some(arg) = args.split(|&b| b == 0).find(|a| a.starts_with(INDEX_ARG)) else {
        return Some(0);
    };
    let digits = &arg[INDEX_ARG.len()..];
    let n = core::str::from_utf8(digits).ok()?.parse::<usize>().ok()?;
    (n < MAX && digits.iter().all(u8::is_ascii_digit)).then_some(n)
}

/// The service name of instance `n`.
pub fn name_of(n: usize) -> Option<&'static str> {
    NAMES.get(n).copied()
}

/// The endpoint instance `n` answers the kernel on.
pub fn reply_of(n: usize) -> Option<u64> {
    REPLIES.get(n).copied()
}

/// Set at start, before the first request is served.
pub fn set(n: usize) {
    if n < MAX {
        INDEX.store(n, Ordering::Relaxed);
    }
}

pub fn index() -> usize {
    INDEX.load(Ordering::Relaxed)
}

pub fn name() -> &'static str {
    name_of(index()).unwrap_or(NAMES[0])
}

pub fn reply_endpoint() -> u64 {
    reply_of(index()).unwrap_or(KERNEL_REPLY_ENDPOINT)
}
