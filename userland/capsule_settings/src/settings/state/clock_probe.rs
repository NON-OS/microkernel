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
//! What the audio service said when the Sound page asked whether this
//! Reads the clock each time the Network page opens, so its row says what
//! the clock reads now.

use nonos_libc::{time_rtc_into, RtcTime};

use super::clock::{judge, Clock};

pub fn probe_clock() -> Clock {
    let mut t = RtcTime::default();
    if time_rtc_into(&mut t) != 0 {
        return Clock::Unset;
    }
    judge(
        u64::from(t.year) * 10_000_000_000
            + u64::from(t.month) * 100_000_000
            + u64::from(t.day) * 1_000_000
            + u64::from(t.hour) * 10_000
            + u64::from(t.minute) * 100
            + u64::from(t.second),
    )
}
