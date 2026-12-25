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

//! A time left in words a person reads, rounded as a person would say it:
//! under five minutes "less than 5 minutes"; under an hour to the nearest
//! five minutes; then to the nearest ten. A day or more is no estimate a
//! battery's rate supports, and reads as unknown (None).

/// From this many minutes on, the time is not said.
pub const DAY: u32 = 24 * 60;

/// The rounded hours and minutes of `m`, None past a day; (0, 0) stands
/// for "less than 5 minutes".
pub fn rounded(m: u32) -> Option<(u32, u32)> {
    let r = match m {
        0..=4 => return Some((0, 0)),
        5..=59 => (m + 2) / 5 * 5,
        _ => (m + 5) / 10 * 10,
    };
    (r < DAY).then_some((r / 60, r % 60))
}

fn number(buf: &mut [u8], mut at: usize, v: u32) -> usize {
    if v >= 10 {
        buf[at] = b'0' + (v / 10) as u8;
        at += 1;
    }
    buf[at] = b'0' + (v % 10) as u8;
    at + 1
}

fn put(buf: &mut [u8], at: usize, words: &[u8]) -> usize {
    buf[at..at + words.len()].copy_from_slice(words);
    at + words.len()
}

/// "about 2 hours 30 minutes", "about 1 hour", "about 45 minutes" or "less
/// than 5 minutes" at `at`; None past a day, nothing written.
pub fn words(m: u32, buf: &mut [u8], at: usize) -> Option<usize> {
    let (h, mm) = rounded(m)?;
    if (h, mm) == (0, 0) {
        return Some(put(buf, at, b"less than 5 minutes"));
    }
    let mut n = put(buf, at, b"about ");
    if h > 0 {
        n = number(buf, n, h);
        n = put(buf, n, if h == 1 { b" hour" } else { b" hours" });
    }
    if mm > 0 {
        if h > 0 {
            n = put(buf, n, b" ");
        }
        n = number(buf, n, mm);
        n = put(buf, n, b" minutes");
    }
    Some(n)
}

/// The same time as the bar says it, short: "2 h 30 min", "1 h", "45 min"
/// or "under 5 min" at `at`; None past a day, nothing written.
pub fn short(m: u32, buf: &mut [u8], at: usize) -> Option<usize> {
    let (h, mm) = rounded(m)?;
    if (h, mm) == (0, 0) {
        return Some(put(buf, at, b"under 5 min"));
    }
    let mut n = at;
    if h > 0 {
        n = number(buf, n, h);
        n = put(buf, n, b" h");
    }
    if mm > 0 {
        if h > 0 {
            n = put(buf, n, b" ");
        }
        n = number(buf, n, mm);
        n = put(buf, n, b" min");
    }
    Some(n)
}
