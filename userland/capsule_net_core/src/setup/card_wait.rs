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
//! When to say that no network card started. A device whose driver could
//! not bring it up (virtio_net on a machine with no IOMMU, a card no driver
//! takes) leaves no driver service to bind, and the stack waited silently:
//! the log said nothing, and a person was told to plug in a cable that was
//! already there. Said once, NO_CARD_SAY_MS after the first look with no
//! driver running, and never once one is.

pub const NO_CARD_SAY_MS: i64 = 60_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct CardWait {
    since_ms: Option<i64>,
    said: bool,
}

impl CardWait {
    pub const fn new() -> Self {
        Self { since_ms: None, said: false }
    }

    /// Whether to say it now: `driver` is whether any NIC driver is running.
    pub fn observe(&mut self, now_ms: i64, driver: bool) -> bool {
        if driver {
            self.since_ms = None;
            return false;
        }
        let since = *self.since_ms.get_or_insert(now_ms);
        if self.said || now_ms - since < NO_CARD_SAY_MS {
            return false;
        }
        self.said = true;
        true
    }
}
