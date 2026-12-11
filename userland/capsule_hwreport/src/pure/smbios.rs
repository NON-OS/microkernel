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

//! The line of the firmware from the boot log: the one `[SMBIOS] ` of capsule_acpi
//! line (userland/capsule_acpi/src/smbios.rs). Only a line the log ended
//! with a newline is taken, and the last one when the capsule wrote it
//! more than once, as a restarted capsule does. Its BIOS date is cut to the
//! year before the report takes it: the report carries no date of a day.

pub const PREFIX: &[u8] = b"[SMBIOS] ";

pub fn line(tail: &[u8]) -> Option<&[u8]> {
    let whole = match tail.iter().rposition(|b| *b == b'\n') {
        Some(end) => &tail[..end],
        None => return None,
    };
    whole.split(|b| *b == b'\n').rfind(|l| l.starts_with(PREFIX))
}

/// The date inside `(...)` after `, BIOS `, cut to its year: `02/06/2015`
/// and `2015-02-06` read as `2015`, any other date as `-`.
fn year(date: &[u8]) -> &[u8] {
    let four = |w: &[u8]| w.len() == 4 && w.iter().all(u8::is_ascii_digit);
    match date {
        d if four(d) => d,
        d if d.len() == 10 && d[2] == b'/' && d[5] == b'/' && four(&d[6..]) => &d[6..],
        d if d.len() == 10 && d[4] == b'-' && d[7] == b'-' && four(&d[..4]) => &d[..4],
        _ => b"-",
    }
}

/// `line` with its BIOS date cut to the year, written into `out`; the line
/// as it is when it names no BIOS date, and None when it does not fit.
pub fn year_only<'a>(line: &[u8], out: &'a mut [u8]) -> Option<&'a [u8]> {
    let bios = line.windows(7).position(|w| w == b", BIOS ");
    let open = bios.and_then(|b| line[b..].windows(2).position(|w| w == b" (").map(|o| b + o + 2));
    let close = open.and_then(|o| line[o..].iter().position(|c| *c == b')').map(|c| o + c));
    let parts: [&[u8]; 3] = match (open, close) {
        (Some(o), Some(c)) => [&line[..o], year(&line[o..c]), &line[c..]],
        _ => [line, b"", b""],
    };
    let mut at = 0;
    for p in parts {
        out.get_mut(at..at + p.len())?.copy_from_slice(p);
        at += p.len();
    }
    out.get(..at)
}
