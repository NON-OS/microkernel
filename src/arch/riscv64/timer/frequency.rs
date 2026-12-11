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

//! The timebase frequency: `set_frequency` from the device tree and its
//! readers.

use core::sync::atomic::{AtomicU64, Ordering};

static TIMER_FREQ: AtomicU64 = AtomicU64::new(10_000_000);

pub fn set_frequency(hz: u64) {
    if hz != 0 {
        TIMER_FREQ.store(hz, Ordering::Release);
    }
}

pub(super) fn frequency() -> u64 {
    TIMER_FREQ.load(Ordering::Acquire)
}

/// The timebase in hertz, or None while nothing has set it.
pub fn frequency_hz() -> Option<u64> {
    Some(frequency()).filter(|&hz| hz > 0)
}
