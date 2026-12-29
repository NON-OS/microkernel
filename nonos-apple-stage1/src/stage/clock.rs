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

//! The time of day for the handoff, read with caching on through the map
//! that keeps every device window Device memory.

use super::cores::counter;
use crate::adt::Adt;
use crate::adt_clock;
use crate::spmi_read::Bus;
use crate::wall_clock;

/// The window of the controller `adt_clock::find` took from the ADT.
struct Mmio(u64);

impl Bus for Mmio {
    fn read(&mut self, at: u64) -> u32 {
        // SAFETY: `at` is one of the offsets of spmi_read.rs, 4-byte aligned
        // and inside the window `find` checked, which is mapped Device.
        unsafe { core::ptr::read_volatile((self.0 + at) as *const u32) }
    }
    fn write(&mut self, at: u64, value: u32) {
        // SAFETY: as for `read`; spmi_read.rs writes a read command, or
        // clears the event of its own reply, and nothing else.
        unsafe { core::ptr::write_volatile((self.0 + at) as *mut u32, value) };
    }
    fn pause(&mut self) {
        let (from, freq) = counter();
        while counter().0.wrapping_sub(from) < freq / 500_000 {
            core::hint::spin_loop();
        }
    }
}

/// Milliseconds since 1970, or 0, the word of the handoff for no clock.
pub(super) fn unix_ms(adt: &Adt<'_>) -> u64 {
    adt_clock::find(adt).and_then(|c| wall_clock::read(&mut Mmio(c.window.0), &c)).unwrap_or(0)
}
