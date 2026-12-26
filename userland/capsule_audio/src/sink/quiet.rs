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

//! A driver that missed an answer is left alone for QUIET_MS: no call goes
//! to it in that time, so a wedged driver costs the service one wait, not
//! one per call. The pump's retries, every handler that asks the driver and
//! the move to or from the USB device all go through the one call, so all
//! keep this rule. While a driver is quiet its calls fail at once, which
//! the status reads as not answering.
//!
//! No crate paths here, so the host proofs mount this file as it is.

use core::sync::atomic::{AtomicI64, AtomicU32, Ordering::Relaxed};

/// How long a driver that missed an answer gets no calls.
pub const QUIET_MS: i64 = 5_000;
/// More than the drivers one service talks to: the fixed sink and USB.
const SLOTS: usize = 4;

/// The drivers that missed an answer, each with the time it may be called
/// again. Port 0 is a free slot.
pub struct Quiet {
    ports: [AtomicU32; SLOTS],
    until: [AtomicI64; SLOTS],
}

impl Default for Quiet {
    fn default() -> Self {
        Self::new()
    }
}

impl Quiet {
    pub const fn new() -> Quiet {
        Quiet {
            ports: [const { AtomicU32::new(0) }; SLOTS],
            until: [const { AtomicI64::new(0) }; SLOTS],
        }
    }

    fn slot(&self, port: u32) -> Option<usize> {
        (0..SLOTS).find(|&i| self.ports[i].load(Relaxed) == port)
    }

    /// Whether `port` may be called at `now`.
    pub fn may_call(&self, port: u32, now: i64) -> bool {
        self.slot(port).is_none_or(|i| now >= self.until[i].load(Relaxed))
    }

    /// `port` did not answer at `now`: no calls to it for QUIET_MS.
    pub fn missed(&self, port: u32, now: i64) {
        let i = self.slot(port).or_else(|| self.slot(0)).unwrap_or_else(|| self.soonest());
        self.ports[i].store(port, Relaxed);
        self.until[i].store(now.saturating_add(QUIET_MS), Relaxed);
    }

    /// `port` answered: it may be called at once again.
    pub fn answered(&self, port: u32) {
        if let Some(i) = self.slot(port) {
            self.ports[i].store(0, Relaxed);
        }
    }

    /// With every slot taken, the one whose quiet ends first.
    fn soonest(&self) -> usize {
        (0..SLOTS).min_by_key(|&i| self.until[i].load(Relaxed)).unwrap_or(0)
    }
}
