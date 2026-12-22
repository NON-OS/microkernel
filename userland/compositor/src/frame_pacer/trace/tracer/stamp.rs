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

//! The stages of a traced frame (tracer.rs): the request it answers and
//! how long that waited, the input it shows, when it began, the composite
//! and the flip, and a buffer scanned out with no composite. Each is one
//! test of a flag when the tracer is off.

use super::super::clock;
use super::super::posted::Posted;
use super::Tracer;
use crate::state::damage::Rect;

impl Tracer {
    /// A request a frame will answer was received; it was queued at
    /// `queued_ms` on the uptime clock, and waited from then to now. A stamp
    /// past now (the two readings' rounding) is no wait; a stamp of zero is
    /// one the kernel did not give, and no wait is said.
    pub fn client(&mut self, queued_ms: u64) {
        if self.on {
            let now = clock::now(self.src);
            let waited = (queued_ms != 0).then(|| clock::millis().saturating_sub(queued_ms));
            self.rec.client(waited, now);
        }
    }

    /// Input posted as `posted` says (posted.rs): the frame showing it says when.
    pub fn input(&mut self, posted: Posted) {
        if self.on && self.posted.is_none() {
            self.posted = Some(posted);
        }
    }

    pub fn begin(&mut self) {
        if self.on {
            self.rec.start = clock::now(self.src);
        }
    }

    pub fn composed(&mut self, since: u64, r: Rect) {
        if self.on {
            let spent = clock::now(self.src).saturating_sub(since);
            self.rec.composed(spent, r.width, r.height);
        }
    }

    pub fn flipped(&mut self, since: u64) {
        if self.on {
            self.rec.flipped(clock::now(self.src).saturating_sub(since));
        }
    }

    /// The frame scanned client buffer `handle` out with no composite.
    pub fn scanned(&mut self, handle: u64) {
        if self.on {
            self.rec.direct = handle;
        }
    }
}
