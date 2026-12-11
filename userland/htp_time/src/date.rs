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

//! The time of an HTTP Date header, in the one form a server must send (RFC 9110
//! 5.6.7, IMF-fixdate): "Sun, 06 Nov 1994 08:49:37 GMT", as Unix seconds.
//! Anything else, the obsolete forms included, is not read: a clock is not
//! set from a date it had to guess at.

const MONTHS: [&[u8; 3]; 12] = [
    b"Jan", b"Feb", b"Mar", b"Apr", b"May", b"Jun", b"Jul", b"Aug", b"Sep", b"Oct", b"Nov", b"Dec",
];
const DAYS: [&[u8; 3]; 7] = [b"Mon", b"Tue", b"Wed", b"Thu", b"Fri", b"Sat", b"Sun"];

/// The Unix second `value` names, or None when it is not IMF-fixdate, names
/// no real day, or its weekday is not that of that day.
pub fn parse(value: &[u8]) -> Option<i64> {
    let v = value.strip_suffix(b"\r").unwrap_or(value);
    if v.len() != 29 || &v[3..5] != b", " || &v[25..] != b" GMT" {
        return None;
    }
    let num = |a: usize, n: usize| -> Option<i64> {
        v.get(a..a + n)?
            .iter()
            .try_fold(0i64, |acc, c| c.is_ascii_digit().then(|| acc * 10 + i64::from(c - b'0')))
    };
    let seps = [(7, b' '), (11, b' '), (16, b' '), (19, b':'), (22, b':')];
    if seps.iter().any(|&(i, c)| v[i] != c) {
        return None;
    }
    let (day, year) = (num(5, 2)?, num(12, 4)?);
    let month = MONTHS.iter().position(|m| &v[8..11] == *m)? as i64 + 1;
    let (h, m, s) = (num(17, 2)?, num(20, 2)?, num(23, 2)?);
    if !(1..=days_in(year, month)).contains(&day) || h > 23 || m > 59 || s > 60 {
        return None;
    }
    let days = days_from_civil(year, month, day);
    // 1970-01-01 was a Thursday, DAYS[3].
    if &v[..3] != DAYS[(days + 3).rem_euclid(7) as usize] {
        return None;
    }
    Some(days * 86_400 + h * 3600 + m * 60 + s.min(59))
}

fn days_in(year: i64, month: i64) -> i64 {
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days from 1970-01-01 to the civil date (Howard Hinnant algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
