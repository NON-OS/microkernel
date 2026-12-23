// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Numbers and times as the screens write them.

/// The decimal digits of `n`.
pub fn dec(n: u64) -> Digits {
    let mut d = Digits { buf: [0; 20], at: 20 };
    let mut n = n;
    loop {
        d.at -= 1;
        d.buf[d.at] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break d;
        }
    }
}

pub struct Digits {
    buf: [u8; 20],
    at: usize,
}

impl Digits {
    pub fn as_bytes(&self) -> &[u8] {
        &self.buf[self.at..]
    }
}

/// A time as the kernel log writes it: seconds right-aligned in five
/// places, a point and milliseconds in three, in brackets: `[    0.017]`.
pub fn stamp(ms: u32) -> [u8; 11] {
    let mut out = *b"[    0.000]";
    let (s, m) = (ms / 1000, ms % 1000);
    out[7] = b'0' + (m / 100) as u8;
    out[8] = b'0' + (m / 10 % 10) as u8;
    out[9] = b'0' + (m % 10) as u8;
    let sd = dec(s as u64);
    let digits = sd.as_bytes();
    let n = digits.len().min(5);
    out[6 - n..6].copy_from_slice(&digits[digits.len() - n..]);
    out
}
