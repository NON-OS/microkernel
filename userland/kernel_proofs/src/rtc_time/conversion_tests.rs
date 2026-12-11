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
//! The conversions of the CMOS clock, held to what they state: BCD both ways,
//! the calendar weekday and day of year, and Unix time both ways.

use super::bcd::is_valid_bcd;
use super::calendar::day_of_year;
use super::conversion::{bcd_to_bin, bin_to_bcd, day_name, day_of_week, month_name};
use super::conversion::{datetime_to_unix, unix_to_datetime};

#[test]
fn bcd_round_trips_every_two_digit_value_and_refuses_a_hex_digit() {
    let mut n = 0u8;
    while n < 100 {
        let b = bin_to_bcd(n);
        assert!(is_valid_bcd(b), "{n}");
        assert_eq!(bcd_to_bin(b), n);
        n += 1;
    }
    assert!(!is_valid_bcd(0x1A) && !is_valid_bcd(0xA1));
}

#[test]
fn the_calendar_names_known_days() {
    assert_eq!(day_name(day_of_week(1970, 1, 1)), "Thursday");
    assert_eq!(day_name(day_of_week(2000, 1, 1)), "Saturday");
    assert_eq!(day_name(day_of_week(2026, 12, 6)), "Sunday");
    assert_eq!((day_name(0), day_name(8)), ("Unknown", "Unknown"));
    assert_eq!((month_name(1), month_name(12)), ("January", "December"));
    assert_eq!(
        (day_of_year(2024, 12, 31), day_of_year(2023, 3, 1), day_of_year(2024, 3, 1)),
        (366, 60, 61)
    );
}

#[test]
fn unix_time_round_trips_through_the_calendar() {
    let t = unix_to_datetime(0);
    assert_eq!((t.year, t.month, t.day, t.hour, t.minute, t.second), (1970, 1, 1, 0, 0, 0));
    for (y, mo, d, h, mi, s) in
        [(2000, 2, 29, 12, 0, 1), (2026, 12, 6, 23, 59, 59), (2038, 1, 19, 3, 14, 8)]
    {
        let back = unix_to_datetime(datetime_to_unix(y, mo, d, h, mi, s));
        assert_eq!(
            (back.year, back.month, back.day, back.hour, back.minute, back.second),
            (y, mo, d, h, mi, s)
        );
    }
}
