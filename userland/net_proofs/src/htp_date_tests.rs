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

//! An HTTP Date header read as Unix seconds: IMF-fixdate only, every real
//! day of four centuries, and nothing a clock should not be set from.

use crate::htp::date::parse;

/// IMF-fixdate for Unix second `t`, written here independently.
fn fixdate(t: i64) -> String {
    let (days, secs) = (t.div_euclid(86_400), t.rem_euclid(86_400));
    let wd = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][(days + 3).rem_euclid(7) as usize];
    let (mut y, mut d) = (1970i64, days);
    let leap = |y: i64| (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    loop {
        let n = if leap(y) { 366 } else { 365 };
        if d < n { break; }
        d -= n;
        y += 1;
    }
    let lens = [31, if leap(y) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut m = 0;
    while d >= lens[m] {
        d -= lens[m];
        m += 1;
    }
    let mon = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][m];
    format!("{wd}, {:02} {mon} {y} {:02}:{:02}:{:02} GMT", d + 1, secs / 3600, secs / 60 % 60, secs % 60)
}

#[test]
fn the_rfc_example_and_every_day_of_four_centuries_read_back() {
    assert_eq!(parse(b"Sun, 06 Nov 1994 08:49:37 GMT"), Some(784_111_777));
    assert_eq!(parse(b"Thu, 01 Jan 1970 00:00:00 GMT"), Some(0));
    assert_eq!(parse(b"Sun, 06 Nov 1994 08:49:37 GMT\r"), Some(784_111_777));
    let mut t = 0i64;
    while t < 146_097 * 86_400 {
        assert_eq!(parse(fixdate(t).as_bytes()), Some(t), "{}", fixdate(t));
        t += 86_400 + 3_607;
    }
}

#[test]
fn nothing_but_a_real_imf_fixdate_is_read() {
    for bad in [
        &b"Sunday, 06-Nov-94 08:49:37 GMT"[..],
        b"Sun Nov  6 08:49:37 1994",
        b"Mon, 06 Nov 1994 08:49:37 GMT",
        b"Sun, 06 Nov 1994 08:49:37 UTC",
        b"Sun, 31 Nov 1994 08:49:37 GMT",
        b"Thu, 29 Feb 2001 00:00:00 GMT",
        b"Sun, 06 Nov 1994 24:00:00 GMT",
        b"Sun, 06 Xyz 1994 08:49:37 GMT",
        b"Sun, 0x Nov 1994 08:49:37 GMT",
        b"Sun,  6 Nov 1994 08:49:37 GMT",
        b"",
    ] {
        assert_eq!(parse(bad), None, "{}", String::from_utf8_lossy(bad));
    }
    assert_eq!(parse(b"Thu, 29 Feb 2024 00:00:00 GMT"), Some(1_709_164_800), "a leap day");
    assert_eq!(parse(b"Sat, 31 Dec 2016 23:59:60 GMT"), parse(b"Sat, 31 Dec 2016 23:59:59 GMT"), "a leap second holds");
}
