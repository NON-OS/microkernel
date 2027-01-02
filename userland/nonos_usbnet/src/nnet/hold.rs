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

//! The link read down for a while after a lost device was replaced. The next
//! one can be bound before net.core asks: told of no drop, it kept the lease
//! of the network behind the last one. A clock, not a count of answers:
//! net.core waits a few milliseconds for each (device/budget.rs), and the
//! calls it gave up on while a device was being bound wait in the inbox and
//! are answered first, with nobody listening.

/// net.core looks at the bound link once a second (iface/link_watch.rs), and
/// its loop, on a clock read a little earlier, can come too soon and skip a
/// look: two seconds then pass between two.
pub const DOWN_FOR_MS: u64 = 3_000;

/// The uptime until which the link reads down; `None` when nothing is held.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Hold(Option<u64>);

impl Hold {
    /// A device was lost: down until the next one has been bound a while.
    pub fn lost(&mut self) {
        self.0 = Some(u64::MAX);
    }

    /// A device was bound at `now`; the first since start holds nothing.
    pub fn bound(&mut self, now: u64) {
        self.0 = self.0.map(|_| now.saturating_add(DOWN_FOR_MS));
    }

    /// The clock reads `now`, taken once a request has come.
    pub fn tell(&mut self, now: u64) {
        self.0 = self.0.filter(|until| now < *until);
    }

    /// The link to answer with, of a device that says `up`.
    pub fn link(&self, up: bool) -> bool {
        up && self.0.is_none()
    }
}
