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
//! one reader. A record is an interface report descriptor, one of its
//! reports, or a feature report it was asked for. A record that does not fit
//! what is free is refused whole and counted, never cut short or written over
//! an unread one.
//!
//! The record on the wire is in hid_record.rs. Its sequence counts every
//! record offered, kept or refused, so the reader sees a gap where one was
//! refused.

extern crate alloc;
use alloc::collections::VecDeque;
use alloc::vec::Vec;

pub use super::hid_record::{BYTES_MAX, HDR, KIND_DESCRIPTOR, KIND_FEATURE, KIND_REPORT};

/// Bytes the channel holds, headers included: the largest record always
/// fits an empty channel.
pub const CAPACITY: usize = 1 << 17;
const _: () = assert!(HDR + BYTES_MAX <= CAPACITY);

/// Why no record came out; each leaves the channel as it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TakeError {
    Empty,
    /// The oldest record is longer than the room given.
    TooSmall,
    /// The heap could not hold the copy.
    NoMemory,
}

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
        if !fits || !matches!(kind, KIND_DESCRIPTOR | KIND_REPORT | KIND_FEATURE) {
            self.refused = self.refused.saturating_add(1);
            return false;
        }
        let len = (bytes.len() as u16).to_le_bytes();
        self.buf.extend([kind, iface, len[0], len[1]]);
        self.buf.extend(seq.to_le_bytes());
        self.buf.extend(bytes);
        true
    }

    /// The oldest record, header and bytes, when it fits `room`.
    pub fn take(&mut self, room: usize) -> Result<Vec<u8>, TakeError> {
        let (Some(&lo), Some(&hi)) = (self.buf.get(2), self.buf.get(3)) else {
            return Err(TakeError::Empty);
        };
        let n = HDR + usize::from(u16::from_le_bytes([lo, hi]));
        if n > room {
            return Err(TakeError::TooSmall);
        }
        let mut out = Vec::new();
        out.try_reserve_exact(n).map_err(|_| TakeError::NoMemory)?;
        out.extend(self.buf.drain(..n));
        Ok(out)
    }
}
