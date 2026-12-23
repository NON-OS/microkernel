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

//! Hashes and counts as text.

use alloc::format;
use alloc::string::String;

/// The whole value, 64 digits for a hash.
pub fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        for n in [b >> 4, b & 15] {
            out.push(char::from_digit(u32::from(n), 16).unwrap_or('0'));
        }
    }
    out
}

/// The first and last eight digits, enough to hold against another copy by
/// eye. The detail page always has the whole value.
pub fn short(bytes: &[u8]) -> String {
    let all = hex(bytes);
    if all.len() <= 19 {
        return all;
    }
    format!("{}...{}", &all[..8], &all[all.len() - 8..])
}

/// "1 program", "7 programs".
pub fn count(n: usize, one: &str) -> String {
    let s = if n == 1 { "" } else { "s" };
    format!("{n} {one}{s}")
}

/// A time after the start of the kernel: "4 s", "2 min 5 s", "3 h 20 min".
pub fn after_boot(ms: u64) -> String {
    let s = ms / 1000;
    match s {
        0..=59 => format!("{s} s after boot"),
        60..=3599 => format!("{} min {} s after boot", s / 60, s % 60),
        _ => format!("{} h {} min after boot", s / 3600, s % 3600 / 60),
    }
}
