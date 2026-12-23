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

//! One ask of the toolchain list for a pass of the block layer (keep.rs),
//! pure over atomics, so `kernel_proofs` holds it: one pass at a time,
//! each counted and stamped before it runs, spaced and bounded by
//! keep_rule.rs, and the running mark let go on every way out, so a call
//! that starts no pass never holds the list back from the next.

use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use super::keep_rule::{may_ask, TRIES};

/// The passes of one boot.
pub(crate) struct Asks {
    /// A pass is running; another caller starts none.
    running: AtomicBool,
    /// Passes started, and when the last started (uptime milliseconds).
    tries: AtomicU32,
    last: AtomicU64,
}

/// What one ask came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Asked {
    /// A pass ran and kept a disk.
    Kept,
    /// A pass ran and kept none; later passes remain.
    Missed,
    /// A pass ran and kept none, and it was the last the boot asks for.
    Spent,
    /// No pass: another is running, its wait is not over, or none remain.
    Held,
}

impl Asks {
    pub(crate) const fn new() -> Self {
        Self { running: AtomicBool::new(false), tries: AtomicU32::new(0), last: AtomicU64::new(0) }
    }

    /// Runs `pass` at `now` when no pass is running and keep_rule.rs lets
    /// one start; `pass` says whether it kept a disk.
    pub(crate) fn ask(&self, now: u64, pass: impl FnOnce() -> bool) -> Asked {
        if self.running.swap(true, Ordering::Acquire) {
            return Asked::Held;
        }
        let tries = self.tries.load(Ordering::Relaxed);
        let asked = if may_ask(tries, self.last.load(Ordering::Relaxed), now) {
            let tries = tries.saturating_add(1);
            self.tries.store(tries, Ordering::Relaxed);
            self.last.store(now, Ordering::Relaxed);
            match (pass(), tries >= TRIES) {
                (true, _) => Asked::Kept,
                (false, true) => Asked::Spent,
                (false, false) => Asked::Missed,
            }
        } else {
            Asked::Held
        };
        self.running.store(false, Ordering::Release);
        asked
    }
}
