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

//! Pointer events the kernel's input queue had no room for, counted and said
//! in plain words (say.rs) by the rule HID over I2C says its dropped input
//! by (drop_run): when a run begins, every SAY_EVERY drops, and with how
//! many were lost once SETTLE posts in a row have gone through.

use core::sync::atomic::{AtomicU64, Ordering};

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
    match say {
        Say::Nothing => {}
        Say::Began => crate::say::dropping(),
        Say::Many(n) => crate::say::dropping_still(n),
        Say::Ended(n) => crate::say::dropped(n, TOTAL.load(Ordering::Relaxed)),
    }
}
