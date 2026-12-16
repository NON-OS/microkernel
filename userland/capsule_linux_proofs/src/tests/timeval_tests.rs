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

//! A timeval of utimes, futimesat or utime as milliseconds
//! (file/owner/timeval.rs): microseconds below a million are taken and
//! truncated to the millisecond, a million or more is EINVAL.

use crate::calls::timeval::timeval_ms;

#[test]
fn seconds_and_microseconds_become_milliseconds() {
    assert_eq!(timeval_ms(0, 0), Some(0));
    assert_eq!(timeval_ms(1, 999_999), Some(1_999));
    assert_eq!(timeval_ms(1_700_000_000, 250_000), Some(1_700_000_000_250));
}

#[test]
fn a_million_microseconds_or_more_is_refused() {
    assert_eq!(timeval_ms(5, 1_000_000), None);
    assert_eq!(timeval_ms(5, u64::MAX), None);
}

#[test]
fn a_time_past_the_range_saturates_rather_than_wraps() {
    assert_eq!(timeval_ms(u64::MAX, 0), Some(u64::MAX));
}
