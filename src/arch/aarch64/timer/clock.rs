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

//! The monotonic clock: CNTPCT_EL0 in nanoseconds and microseconds.

use super::generic::{current_count, ticks_to_microseconds, ticks_to_nanoseconds};

pub fn current_time_ns() -> u64 {
    ticks_to_nanoseconds(current_count())
}

pub fn current_time_us() -> u64 {
    ticks_to_microseconds(current_count())
}
