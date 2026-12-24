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

//! Input this driver posts that the kernel's input queue had no room for,
//! keys and pointer alike, counted and said in plain words by the rule HID
//! over I2C says its dropped input by (drop_run): when a run begins, every
//! SAY_EVERY drops, and with how many were lost once SETTLE posts in a row
//! have gone through. One run for every device this driver serves.

use core::sync::atomic::{AtomicU64, Ordering};

use nonos_libc::slice::bytes::debug_line;

use crate::drop_run::{DropRun, Say};

static LOST: AtomicU64 = AtomicU64::new(0);
static THROUGH: AtomicU64 = AtomicU64::new(0);
/// Every post the queue refused since the driver started.
static TOTAL: AtomicU64 = AtomicU64::new(0);

/// Count one post: `ok` false when the queue refused it.
pub fn note(ok: bool) {
    if !ok {
        TOTAL.fetch_add(1, Ordering::Relaxed);
    }
    let run =
        DropRun { lost: LOST.load(Ordering::Relaxed), through: THROUGH.load(Ordering::Relaxed) };
    let (next, say) = run.step(u64::from(!ok), ok);
    LOST.store(next.lost, Ordering::Relaxed);
    THROUGH.store(next.through, Ordering::Relaxed);
    let line = match say {
        Say::Nothing => return,
        Say::Began => alloc::string::String::from(
            "driver.virtio_input: the system's input queue is full; key and pointer input is \
             being dropped\n",
        ),
        Say::Many(n) => alloc::format!(
            "driver.virtio_input: {n} key and pointer events dropped so far; the queue is full\n"
        ),
        Say::Ended(n) => alloc::format!(
            "driver.virtio_input: key and pointer input gets through again; {n} events were \
             dropped ({} since start): a key or click may be missing, or the pointer may have \
             jumped\n",
            TOTAL.load(Ordering::Relaxed)
        ),
    };
    let _ = debug_line(line.as_bytes());
}
