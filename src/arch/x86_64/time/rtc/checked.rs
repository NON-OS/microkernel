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

//! The reading the wall clock takes (NKA-2026-083). It took read_rtc, which
//! turns a failed read into an all-zero time, and a day of 0 underflowed in
//! datetime_to_unix and aborted the kernel at boot. Now a reading that fails
//! or that validate refuses gives no time at all, which wall_clock treats as
//! a board without a clock.

use super::read::read_rtc_checked;

/// Seconds since the Unix epoch from a whole, valid reading, or None.
pub fn read_valid_unix_timestamp() -> Option<u64> {
    let time = read_rtc_checked().ok()?;
    time.validate().ok()?;
    Some(time.to_unix_timestamp())
}
