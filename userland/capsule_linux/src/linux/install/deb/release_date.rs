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

//! The Date field of a Release file, in seconds since 1970 (NKA-2026-120).
//!
//! Debian writes it as RFC 2822 in UTC: `Date: Sat, 08 Nov 2025 10:21:56 UTC`.
//! A date in any other zone, or one that does not read whole, is no date.

const MONTHS: [&str; 12] =
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const UTC: [&str; 4] = ["UTC", "GMT", "+0000", "Z"];

/// The first Date line of the header of a Release, read whole, or None.
pub fn release_date(text: &str) -> Option<u64> {
    let line = text.lines().take_while(|l| !l.is_empty()).find_map(|l| l.strip_prefix("Date:"))?;
    let mut f = line.split_whitespace().skip_while(|w| w.ends_with(','));
    let day: u32 = f.next()?.parse().ok()?;
    let named = f.next()?;
    let month = MONTHS.iter().position(|m| *m == named)? as u32 + 1;
    let year: u32 = f.next()?.parse().ok()?;
    let mut hms = f.next()?.split(':').map(|n| n.parse::<u32>().ok());
    let (h, m, s) = (hms.next()??, hms.next()??, hms.next()??);
    let zoned = UTC.contains(&f.next()?) && hms.next().is_none() && f.next().is_none();
    let fits = (1970..=9999).contains(&year) && (1..=days_in(year, month)).contains(&day);
    (zoned && fits && h < 24 && m < 60 && s < 61)
        .then(|| days_from_epoch(year, month, day) * 86_400 + u64::from(h * 3600 + m * 60 + s))
}

fn leap(y: u32) -> bool {
    y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400))
}

fn days_in(y: u32, m: u32) -> u32 {
    match m {
        2 => 28 + u32::from(leap(y)),
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days from 1970-01-01 to a date on or after it.
fn days_from_epoch(y: u32, m: u32, d: u32) -> u64 {
    let years = (1970..y).map(|y| 365 + u64::from(leap(y))).sum::<u64>();
    let months = (1..m).map(|m| u64::from(days_in(y, m))).sum::<u64>();
    years + months + u64::from(d - 1)
}
