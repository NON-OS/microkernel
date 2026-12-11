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

//! Every date field an RTC can hand over, including the all-zero time a
//! failed read became: the conversion never aborts, validate refuses every
//! reading that is no date, and the wall clock takes only a valid one.

use super::types::RtcTime;
use super::unix::datetime_to_unix;

const WALL: &str = include_str!("../../../../src/arch/wall_clock.rs");
const CHECKED: &str = include_str!("../../../../src/arch/x86_64/time/rtc/checked.rs");

#[test]
fn every_day_and_month_converts_without_aborting() {
    for year in [1970u16, 1999, 2000, 2024, 2099] {
        for month in 0..=255u8 {
            for day in 0..=255u8 {
                let _ = datetime_to_unix(year, month, day, 0, 0, 0);
            }
        }
    }
    assert_eq!(datetime_to_unix(1970, 1, 0, 0, 0, 0), datetime_to_unix(1970, 1, 1, 0, 0, 0));
}

#[test]
fn validate_refuses_a_day_or_month_of_zero_and_the_failed_read() {
    assert!(RtcTime::default().validate().is_err(), "the all-zero time");
    for day in 0..=255u8 {
        let t = RtcTime::new(2026, 12, day, 12, 0, 0);
        assert_eq!(t.validate().is_ok(), (1..=31).contains(&day), "day {day}");
    }
    for month in 0..=255u8 {
        let t = RtcTime::new(2026, month, 1, 12, 0, 0);
        assert_eq!(t.validate().is_ok(), (1..=12).contains(&month), "month {month}");
    }
}

#[test]
fn the_wall_clock_takes_only_a_valid_reading() {
    assert!(WALL.contains("return crate::arch::x86_64::time::rtc::read_valid_unix_timestamp();"));
    let read = CHECKED.find("read_rtc_checked().ok()?").expect("the checked read");
    let valid = CHECKED.find("time.validate().ok()?").expect("validate");
    let unix = CHECKED.find("time.to_unix_timestamp()").expect("the conversion");
    assert!(read < valid && valid < unix);
}
