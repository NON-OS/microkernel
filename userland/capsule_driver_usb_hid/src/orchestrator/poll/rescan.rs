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

//! When the poll loop looks at the ports again: every RESCAN_MS while no
//! report comes in, at least every BUSY_RESCAN_MS while reports do, and
//! soon after a read the controller driver answered with an error.

/// The ports wait this long after the last report, and between rescans.
pub const RESCAN_MS: u64 = 64;
/// The longest reports coming in put the ports off. A keyboard pulled out
/// beside a mouse that kept moving was looked for only once the mouse was
/// still, and the key it held repeated into the focused window until then.
pub const BUSY_RESCAN_MS: u64 = 100;
/// How soon after the last look a failed read has the ports looked at: an
/// endpoint whose device went away can answer every read with an error.
pub const FAILED_RESCAN_MS: u64 = 8;

pub struct Rescan {
    next_ms: u64,
    last_ms: u64,
}

impl Rescan {
    /// The ports were just looked at, at `now_ms`.
    pub fn new(now_ms: u64) -> Self {
        Self { next_ms: now_ms.saturating_add(RESCAN_MS), last_ms: now_ms }
    }

    /// A report came in: the devices are in use, the rescan waits, but no
    /// longer than BUSY_RESCAN_MS after the last.
    pub fn heard(&mut self, now_ms: u64) {
        let put_off = self.next_ms.max(now_ms.saturating_add(RESCAN_MS));
        self.next_ms = put_off.min(self.last_ms.saturating_add(BUSY_RESCAN_MS));
    }

    /// A read failed: the ports are looked at FAILED_RESCAN_MS after the
    /// last look, or at once if that is past.
    pub fn failed(&mut self) {
        self.next_ms = self.next_ms.min(self.last_ms.saturating_add(FAILED_RESCAN_MS));
    }

    /// Whether every port is looked at now; if so the next rescan is due
    /// RESCAN_MS on.
    pub fn rescan(&mut self, now_ms: u64) -> bool {
        let due = now_ms >= self.next_ms;
        if due {
            self.last_ms = now_ms;
            self.next_ms = now_ms.saturating_add(RESCAN_MS);
        }
        due
    }
}
