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

//! The bounded channel the driver of MTP hands HID bytes to the HID capsule
//! over (docs/apple/input.md): the kernel moves them, the capsule decodes
//! them, so no HID parser runs in the kernel. One producer, the driver;
//! one reader. A record is an interface report descriptor or one of its
//! reports. A record that does not fit what is free is refused whole and
//! counted, never cut short or written over an unread one.
//!
//! A record on the wire, as `pop` writes it and `record` reads it: kind
//! (1 descriptor, 2 report), interface, length le16, sequence le32, then
//! the bytes. The sequence counts every record offered, kept or refused,
//! so the reader sees a gap where one was refused.

extern crate alloc;
use alloc::collections::VecDeque;

pub const HDR: usize = 8;
/// The longest the bytes of a record may be: the body of a transport packet.
pub const BYTES_MAX: usize = 0xfffc;
/// Bytes the channel holds, headers included: the largest record always
/// fits an empty channel.
pub const CAPACITY: usize = 1 << 17;
const _: () = assert!(HDR + BYTES_MAX <= CAPACITY);
pub const KIND_DESCRIPTOR: u8 = 1;
pub const KIND_REPORT: u8 = 2;

pub struct Relay {
    buf: VecDeque<u8>,
    seq: u32,
    /// Records refused for want of room, or too long.
    pub refused: u64,
}

impl Default for Relay {
    fn default() -> Self {
        Relay { buf: VecDeque::with_capacity(CAPACITY), seq: 0, refused: 0 }
    }
}

impl Relay {
    /// Offer a record; false, and counted, if it is refused.
    pub fn push(&mut self, kind: u8, iface: u8, bytes: &[u8]) -> bool {
        let seq = self.seq;
        self.seq = self.seq.wrapping_add(1);
        let fits = bytes.len() <= BYTES_MAX && self.buf.len() + HDR + bytes.len() <= CAPACITY;
        if !fits || !matches!(kind, KIND_DESCRIPTOR | KIND_REPORT) {
            self.refused = self.refused.saturating_add(1);
            return false;
        }
        let len = (bytes.len() as u16).to_le_bytes();
        self.buf.extend([kind, iface, len[0], len[1]]);
        self.buf.extend(seq.to_le_bytes());
        self.buf.extend(bytes);
        true
    }

    /// The oldest record, header and bytes, into `out`; how long it is.
    /// None when there is none, or `out` cannot hold it, which leaves it.
    pub fn pop(&mut self, out: &mut [u8]) -> Option<usize> {
        if self.buf.len() < HDR {
            return None;
        }
        let len = usize::from(u16::from_le_bytes([self.buf[2], self.buf[3]]));
        let n = HDR + len;
        let out = out.get_mut(..n)?;
        for (o, b) in out.iter_mut().zip(self.buf.drain(..n)) {
            *o = b;
        }
        Some(n)
    }
}

/// A record as the reader takes it: (kind, interface, sequence, bytes), or
/// None for one out of form.
pub fn record(r: &[u8]) -> Option<(u8, u8, u32, &[u8])> {
    let h = r.get(..HDR)?;
    let len = usize::from(u16::from_le_bytes([h[2], h[3]]));
    if !matches!(h[0], KIND_DESCRIPTOR | KIND_REPORT) || len > BYTES_MAX {
        return None;
    }
    let seq = u32::from_le_bytes([h[4], h[5], h[6], h[7]]);
    Some((h[0], h[1], seq, r.get(HDR..HDR + len)?))
}
