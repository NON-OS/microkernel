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

//! Timebase conversions: current time in nanoseconds and microseconds, and
//! ticks to and from nanoseconds at the recorded frequency.

use super::frequency::frequency;
use super::read::read_time;

pub fn current_time_ns() -> u64 {
    ticks_to_ns(read_time())
}

pub fn current_time_us() -> u64 {
    let freq = frequency();
    if freq == 0 {
        return 0;
    }
    read_time().saturating_mul(1_000_000) / freq
}

pub fn ticks_to_ns(ticks: u64) -> u64 {
    let freq = frequency();
    if freq == 0 {
        return 0;
    }
    ticks.saturating_mul(1_000_000_000) / freq
}

pub fn ns_to_ticks(ns: u64) -> u64 {
    ns.saturating_mul(frequency()) / 1_000_000_000
}
