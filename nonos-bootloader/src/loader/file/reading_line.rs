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

//! The line that says which file the firmware is reading and for how long,
//! built in UCS-2 on the stack: the timer callback that writes it
//! (reading.rs) takes no lock and asks for no memory. Pure, so
//! `boot_screen_proofs` holds it.

/// The longest file name the line carries; a longer one is cut, its last
/// character a full stop.
pub const NAME_MAX: usize = 96;
/// Room for "reading ", the name, ", ", ten digits, " s" and CR LF NUL.
pub const LINE_MAX: usize = 8 + NAME_MAX + 2 + 10 + 2 + 3;

/// Writes "reading NAME, SECS s\r\n" and a NUL into `out`, NAME read up to
/// its first NUL; the length with the NUL.
pub fn line(name: &[u16], secs: u32, out: &mut [u16; LINE_MAX]) -> usize {
    let mut n = 0;
    for c in "reading ".encode_utf16() {
        put(out, &mut n, c);
    }
    let len = name.iter().position(|&c| c == 0).unwrap_or(name.len());
    for &c in &name[..len.min(NAME_MAX)] {
        put(out, &mut n, c);
    }
    if len > NAME_MAX {
        out[n - 1] = u16::from(b'.');
    }
    for c in ", ".encode_utf16() {
        put(out, &mut n, c);
    }
    let mut digits = [0u16; 10];
    let (mut d, mut v) = (0, secs);
    loop {
        digits[d] = u16::from(b'0') + (v % 10) as u16;
        d += 1;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    for &c in digits[..d].iter().rev() {
        put(out, &mut n, c);
    }
    for c in " s\r\n\0".encode_utf16() {
        put(out, &mut n, c);
    }
    n
}

fn put(out: &mut [u16; LINE_MAX], n: &mut usize, c: u16) {
    out[*n] = c;
    *n += 1;
}
