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

//! X.509 times (RFC 5280, 4.1.2.5): UTCTime `YYMMDDHHMMSSZ` for years 1950
//! to 2049 and GeneralizedTime `YYYYMMDDHHMMSSZ`, in UTC with seconds and
//! no fraction, read as seconds since 1970-01-01. Any other form, and any
//! time before 1970, is refused.

use crate::der::Der;

pub const UTC_TIME: u8 = 0x17;
pub const GENERALIZED_TIME: u8 = 0x18;

fn digits(s: &[u8]) -> Option<u64> {
    s.iter().try_fold(0u64, |n, &c| c.is_ascii_digit().then(|| n * 10 + u64::from(c - b'0')))
}

/// Days from 1970-01-01 to `y`-`m`-`d` in the proleptic Gregorian
/// calendar, for a year from 1950 to 9999.
fn days(y: u64, m: u64, d: u64) -> Option<i64> {
    let leap = (y.is_multiple_of(4) && !y.is_multiple_of(100)) || y.is_multiple_of(400);
    let month = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let index = usize::try_from(m.checked_sub(1)?).ok()?;
    if d == 0 || d > *month.get(index)? {
        return None;
    }
    let (y, m) = (i64::try_from(y).ok()?, i64::try_from(m).ok()?);
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + i64::try_from(d).ok()? - 1;
    Some(era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468)
}

/// The time in `s`, the content of a UTCTime (`utc`) or GeneralizedTime.
pub fn seconds(s: &[u8], utc: bool) -> Option<u64> {
    let (year, rest) = match (utc, s.len()) {
        (true, 13) => {
            let yy = digits(&s[..2])?;
            (if yy >= 50 { 1900 + yy } else { 2000 + yy }, &s[2..])
        }
        (false, 15) => (digits(&s[..4])?, &s[4..]),
        _ => return None,
    };
    let [m0, m1, d0, d1, h0, h1, n0, n1, s0, s1, b'Z'] = *rest else { return None };
    let f = |a: u8, b: u8| digits(&[a, b]);
    let (month, day, hour) = (f(m0, m1)?, f(d0, d1)?, f(h0, h1)?);
    let (minute, second) = (f(n0, n1)?, f(s0, s1)?);
    if hour > 23 || minute > 59 || second > 59 || year < 1950 {
        return None;
    }
    let secs = days(year, month, day)? * 86_400;
    u64::try_from(secs).ok()?.checked_add(hour * 3600 + minute * 60 + second)
}

/// The next element of `d` as a time, of either form.
pub fn read(d: &mut Der<'_>) -> Option<u64> {
    match d.peek()? {
        UTC_TIME => seconds(d.body(UTC_TIME)?, true),
        GENERALIZED_TIME => seconds(d.body(GENERALIZED_TIME)?, false),
        _ => None,
    }
}
