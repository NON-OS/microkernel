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

//! How long to wait before looking at the ports again while no controller
//! is bound. The USB host sends no word when a device is plugged in, so a
//! machine without an adapter is looked at after 1 s, then 2 s, 4 s, and
//! so on up to once a minute, rather than every second for as long as it
//! runs. Losing a controller starts the waits again from the shortest.

/// The first wait after a pass that found nothing.
pub const FIRST_MS: u64 = 1_000;
/// The longest wait: an adapter plugged in is found within a minute.
pub const MOST_MS: u64 = 60_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Search {
    misses: u32,
}

impl Search {
    pub const fn new() -> Self {
        Self { misses: 0 }
    }

    /// A pass found nothing: the wait before the next one.
    pub fn missed(&mut self) -> u64 {
        let ms = wait_ms(self.misses);
        self.misses = self.misses.saturating_add(1);
        ms
    }

    /// A controller was found or lost: the next miss waits the least again.
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

/// The wait after `misses` passes in a row that found nothing.
pub fn wait_ms(misses: u32) -> u64 {
    (FIRST_MS << misses.min(6)).min(MOST_MS)
}
