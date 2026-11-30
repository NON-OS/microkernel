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
//! Raw packets for net.raw, read strictly: every reader returns `Bad` on
//! How fast net.raw sends for one client: a token bucket, so a scan runs at
//! a steady rate the owner set and a burst is bounded, whatever the client
//! asks. The clock is the caller's, in milliseconds, so it is a plain
//! function of the calls made.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bucket {
    /// Packets that may go at once.
    pub burst: u32,
    /// Packets added per second.
    pub per_sec: u32,
    /// Tokens held, in thousandths of a packet.
    milli: u64,
    last_ms: u64,
}

impl Bucket {
    /// A full bucket at `now_ms`.
    pub fn new(burst: u32, per_sec: u32, now_ms: u64) -> Bucket {
        Bucket { burst, per_sec, milli: u64::from(burst) * 1000, last_ms: now_ms }
    }

    /// Whether one packet may go at `now_ms`; if so it is counted. A clock
    /// that goes back adds nothing.
    pub fn take(&mut self, now_ms: u64) -> bool {
        let elapsed = now_ms.saturating_sub(self.last_ms);
        self.last_ms = self.last_ms.max(now_ms);
        let cap = u64::from(self.burst) * 1000;
        self.milli =
            cap.min(self.milli.saturating_add(elapsed.saturating_mul(u64::from(self.per_sec))));
        if self.milli >= 1000 {
            self.milli -= 1000;
            true
        } else {
            false
        }
    }
}
