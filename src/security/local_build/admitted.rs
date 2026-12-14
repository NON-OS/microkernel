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

//! The programs this kernel admitted in the local form in this boot, each
//! with the required caps its start tag was proved for (ADR 0003, check 9
//! of operation 16). Kept for the boot only, 64 entries, the oldest
//! dropped first, and read by no process. It holds no asker and no time:
//! an entry says the program was admitted, not who started it or why.

use spin::Mutex;

/// The most admissions the table holds.
pub const MAX_ADMITTED: usize = 64;

/// A ring of (measurement, required caps), newest at `next - 1`.
pub struct Admissions {
    entries: [Option<([u8; 32], u64)>; MAX_ADMITTED],
    next: usize,
}

impl Admissions {
    pub const fn new() -> Self {
        Admissions { entries: [None; MAX_ADMITTED], next: 0 }
    }

    /// Record a start that succeeded; a full table drops its oldest entry.
    pub fn record(&mut self, measurement: [u8; 32], caps: u64) {
        self.entries[self.next] = Some((measurement, caps));
        self.next = (self.next + 1) % MAX_ADMITTED;
    }

    /// Whether `measurement` was admitted under a tag for exactly `caps`.
    pub fn holds(&self, measurement: &[u8; 32], caps: u64) -> bool {
        self.entries.iter().flatten().any(|(m, c)| m == measurement && *c == caps)
    }
}

impl Default for Admissions {
    fn default() -> Self {
        Self::new()
    }
}

static ADMITTED: Mutex<Admissions> = Mutex::new(Admissions::new());

/// After a local start succeeded: the program and the caps its tag proved.
pub fn record_admitted(measurement: [u8; 32], requested_caps: u64) {
    ADMITTED.lock().record(measurement, requested_caps);
}

/// Whether this boot admitted `measurement` under a tag for exactly `caps`.
pub fn was_admitted(measurement: &[u8; 32], caps: u64) -> bool {
    ADMITTED.lock().holds(measurement, caps)
}
