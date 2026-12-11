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

//! The bytes the calls that copy capsule artifacts hold together. A call
//! reserves what it will copy before it copies anything and gives it back
//! when it returns, whether it spawned, verified or failed; one that would
//! pass IN_FLIGHT_MAX beside the others, or leave the heap under its floor,
//! is refused ENOMEM and copies nothing.

use core::sync::atomic::{AtomicUsize, Ordering};

use super::bounds::{call_bytes, hold_admitted, Artifact};
use crate::memory::heap::constants::USER_MAP_FLOOR;
use crate::syscall::microkernel::errnos::ERRNO_NOMEM;

static IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);

/// The reservation of a call, released when dropped.
#[must_use = "the reservation is released as soon as it is dropped"]
pub(crate) struct Held(usize);

/// Reserve the bytes `blobs` will take, or ENOMEM.
pub(crate) fn hold(blobs: &[(Artifact, u32)]) -> Result<Held, i64> {
    let total = call_bytes(blobs);
    let free = crate::memory::heap::get_allocator().free_bytes();
    let mut now = IN_FLIGHT.load(Ordering::Acquire);
    loop {
        if !hold_admitted(now, total, free, USER_MAP_FLOOR) {
            return Err(ERRNO_NOMEM);
        }
        match IN_FLIGHT.compare_exchange_weak(now, now + total, Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(_) => return Ok(Held(total)),
            Err(seen) => now = seen,
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        IN_FLIGHT.fetch_sub(self.0, Ordering::AcqRel);
    }
}
