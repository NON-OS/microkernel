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

//! How often a page looks again for hardware that was not there: a
//! machine with no Wi-Fi card or no Bluetooth adapter would otherwise be
//! asked once a second for as long as its page is open. Each look that
//! finds nothing doubles the wait before the next, up to half a minute, so
//! a card or adapter that comes later is still seen; the page says what it
//! lacks once (enter.rs, poll.rs) and the looks never run in a loop. One
//! that is found, or the page opened again, looks at once. Pure, so the
//! proofs count the looks.

/// The first wait after a look found nothing.
pub const FIRST_MS: i64 = 1000;
/// The longest wait between looks.
pub const MOST_MS: i64 = 30_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Absent {
    /// Looks in a row that found nothing.
    pub misses: u32,
    /// When the next look may run, on the uptime clock; none, at once.
    pub next_ms: Option<i64>,
}

impl Absent {
    pub const fn new() -> Self {
        Absent { misses: 0, next_ms: None }
    }

    /// Whether a look may run at `now_ms`.
    pub fn due(&self, now_ms: i64) -> bool {
        self.next_ms.is_none_or(|t| now_ms >= t)
    }

    /// A look at `now_ms` found nothing: the next waits twice as long.
    pub fn missed(&mut self, now_ms: i64) {
        self.next_ms = Some(now_ms.saturating_add(wait_ms(self.misses)));
        self.misses = self.misses.saturating_add(1);
    }

    /// The hardware answered, or the page opened again: look at once.
    pub fn found(&mut self) {
        *self = Absent::new();
    }
}

/// The wait after `misses` looks in a row found nothing.
pub fn wait_ms(misses: u32) -> i64 {
    FIRST_MS.saturating_mul(1i64 << misses.min(5)).min(MOST_MS)
}
