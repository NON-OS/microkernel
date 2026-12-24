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

//! A boxed run's memory ceiling: the pages its whole family holds, every
//! process it forks and every program it execs, against one line. A mapping,
//! a break moved, a reservation committed or a fork past it is refused with
//! ENOMEM; pages given back by munmap, exec or exit are room again. The
//! private folders are held to their own quota (file/system/declared), which
//! the ceiling sets aside whole, so files and pages together stay under it.

use super::preset::Preset;

/// The ceiling of a strict box, files and pages together.
pub const STRICT: u64 = 512 << 20;

/// The most `mem:<MiB>` may name: under the memory the personality tells
/// every guest the machine has (file/system/declared/sizes.rs, MEMORY), so
/// no box is promised more than the machine is said to hold.
pub const MOST_MIB: u64 = 2047;

/// The ceiling a preset gives a run, and none for a preset without one.
pub fn ceiling(preset: Preset) -> Option<u64> {
    match preset {
        Preset::Strict => Some(STRICT),
        Preset::Offline | Preset::Allow | Preset::Learn => None,
    }
}

/// The ceiling of a run: the one its box word named, else its preset's.
pub fn ceiling_of(named: Option<u64>, preset: Preset) -> Option<u64> {
    named.or(ceiling(preset))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    /// The line, files and pages together; None holds no line.
    pub ceiling: Option<u64>,
    /// What the private folders may keep, set aside from the line.
    pub aside: u64,
    /// The pages the family holds now, and the most it held.
    pub pages: u64,
    pub peak: u64,
    /// How many takes were refused.
    pub refused: u64,
}

impl Ledger {
    pub fn new(ceiling: Option<u64>, aside: u64) -> Self {
        Ledger { ceiling, aside, ..Ledger::default() }
    }

    /// The pages the family may hold at most.
    pub fn room(&self) -> Option<u64> {
        self.ceiling.map(|c| c.saturating_sub(self.aside))
    }

    /// `bytes` more pages, if they stay under the line.
    pub fn take(&mut self, bytes: u64) -> bool {
        let then = self.pages.saturating_add(bytes);
        if bytes > 0 && self.room().is_some_and(|room| then > room) {
            self.refused = self.refused.saturating_add(1);
            return false;
        }
        self.pages = then;
        self.peak = self.peak.max(then);
        true
    }

    /// `bytes` pages given back.
    pub fn give(&mut self, bytes: u64) {
        self.pages = self.pages.saturating_sub(bytes);
    }
}
