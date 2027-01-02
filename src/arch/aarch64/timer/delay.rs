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

//! Busy-wait delays in nanoseconds, microseconds and milliseconds.

use super::clock::current_time_ns;
use crate::arch::aarch64::boot::multicore::checkin_wait::CheckinWait;

/// Cut short, and said, when the counter stands still: nothing else would end
/// the wait.
pub fn delay_ns(ns: u64) {
    let start = current_time_ns();
    let mut clock = CheckinWait::new(start);
    loop {
        let now = current_time_ns();
        if now.saturating_sub(start) >= ns {
            return;
        }
        if clock.is_over(now) && clock.stands_still() {
            let mut line = crate::sys::serial::Line::new();
            line.str(b"[TIMER] the counter stands still: a wait of us=").dec(ns / 1000);
            line.str(b" is cut short").end();
            return;
        }
        core::hint::spin_loop();
    }
}

pub fn delay_us(us: u64) {
    delay_ns(us.saturating_mul(1000));
}

pub fn delay_ms(ms: u64) {
    delay_ns(ms.saturating_mul(1_000_000));
}
