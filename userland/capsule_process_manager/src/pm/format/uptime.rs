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

//! A process's uptime as the table shows it (format.rs): seconds, then
//! minutes and seconds, hours and minutes, days and hours.

use super::u32_decimal;

// Uptime as a compact, always-incrementing label: "45s", then "3m05s",
// "1h02m", "2d03h". It changes every refresh for every process, so the table
// reads as live even when a process is sitting idle.
pub fn uptime_human(secs: u64, out: &mut [u8]) -> usize {
    if secs < 60 {
        let n = put(out, 0, secs as u32, false);
        put_unit(out, n, b's') + n
    } else if secs < 3600 {
        let mut n = put(out, 0, (secs / 60) as u32, false);
        n += put_unit(out, n, b'm');
        n += put(out, n, (secs % 60) as u32, true);
        n + put_unit(out, n, b's')
    } else if secs < 86400 {
        let mut n = put(out, 0, (secs / 3600) as u32, false);
        n += put_unit(out, n, b'h');
        n += put(out, n, ((secs % 3600) / 60) as u32, true);
        n + put_unit(out, n, b'm')
    } else {
        let mut n = put(out, 0, (secs / 86400) as u32, false);
        n += put_unit(out, n, b'd');
        n += put(out, n, ((secs % 86400) / 3600) as u32, true);
        n + put_unit(out, n, b'h')
    }
}

// Write `v` at `out[at..]`, optionally zero-padded to two digits; returns bytes
// written.
fn put(out: &mut [u8], at: usize, v: u32, pad2: bool) -> usize {
    let mut used = 0;
    if pad2 && v < 10 && at < out.len() {
        out[at] = b'0';
        used = 1;
    }
    let start = (at + used).min(out.len());
    used + u32_decimal(v, &mut out[start..])
}

fn put_unit(out: &mut [u8], at: usize, unit: u8) -> usize {
    if at < out.len() {
        out[at] = unit;
        1
    } else {
        0
    }
}
