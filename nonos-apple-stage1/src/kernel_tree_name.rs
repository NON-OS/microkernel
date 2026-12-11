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

//! A node name in a fixed buffer, and the cell pairs a 64-bit address
//! and size are written as.

/// A node name, `prefix@hex`, in a fixed buffer.
pub(crate) struct Name {
    buf: [u8; 48],
    len: usize,
}

impl Name {
    pub(crate) fn new(prefix: &str, unit: Option<u64>) -> Self {
        let mut n = Name { buf: [0; 48], len: 0 };
        n.push(prefix.as_bytes());
        if let Some(addr) = unit {
            n.push(b"@");
            n.hex(addr);
        }
        n
    }

    pub(crate) fn push(&mut self, bytes: &[u8]) {
        let end = (self.len + bytes.len()).min(self.buf.len());
        let take = end - self.len;
        self.buf[self.len..end].copy_from_slice(&bytes[..take]);
        self.len = end;
    }

    /// Lower-case hex without leading zeros, as unit addresses are written.
    pub(crate) fn hex(&mut self, v: u64) {
        let digits = (64 - v.leading_zeros()).div_ceil(4).max(1);
        for i in (0..digits).rev() {
            let d = ((v >> (i * 4)) & 0xf) as u8;
            self.push(&[if d < 10 { b'0' + d } else { b'a' + d - 10 }]);
        }
    }

    pub(crate) fn as_str(&self) -> &str {
        // Only ASCII is ever pushed.
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

pub(crate) fn hi_lo(v: u64) -> [u32; 2] {
    [(v >> 32) as u32, v as u32]
}

pub(crate) fn reg2(a: u64, s: u64) -> [u32; 4] {
    let ([ah, al], [sh, sl]) = (hi_lo(a), hi_lo(s));
    [ah, al, sh, sl]
}
