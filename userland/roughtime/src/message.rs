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

//! `Message`: one Roughtime message (RFC 10049 section 4),
//! its header checked whole before any value is read: the count of pairs,
//! offsets that are multiples of four, in order and inside the values, and
//! tags strictly ascending, so no tag appears twice.
//!
//! Not a builder: `request` writes the one message this client sends.

/// More pairs than any message of section 5 holds, so a header cannot have
/// the reader walk tables longer than the messages it reads.
pub const MAX_PAIRS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageError {
    Short,
    Count,
    Offset,
    Order,
}

pub struct Message<'a> {
    offsets: &'a [u8],
    tags: &'a [u8],
    values: &'a [u8],
    pairs: usize,
}

fn word(bytes: &[u8], at: usize) -> Option<u32> {
    let b = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

impl<'a> Message<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, MessageError> {
        let pairs = word(bytes, 0).ok_or(MessageError::Short)? as usize;
        if pairs == 0 || pairs > MAX_PAIRS {
            return Err(MessageError::Count);
        }
        let header = 8 * pairs;
        if bytes.len() < header {
            return Err(MessageError::Short);
        }
        let offsets = &bytes[4..4 * pairs];
        let tags = &bytes[4 * pairs..header];
        let m = Message { offsets, tags, values: &bytes[header..], pairs };
        let mut last = 0;
        for i in 1..pairs {
            let at = m.offset(i);
            if at % 4 != 0 || at < last || at > m.values.len() {
                return Err(MessageError::Offset);
            }
            last = at;
        }
        for i in 1..pairs {
            if m.tag(i - 1) >= m.tag(i) {
                return Err(MessageError::Order);
            }
        }
        Ok(m)
    }

    fn offset(&self, i: usize) -> usize {
        if i == 0 {
            return 0;
        }
        word(self.offsets, 4 * (i - 1)).map_or(usize::MAX, |w| w as usize)
    }

    fn tag(&self, i: usize) -> u32 {
        word(self.tags, 4 * i).unwrap_or(u32::MAX)
    }

    /// The value of `tag`, or none when the message does not carry it.
    pub fn get(&self, tag: u32) -> Option<&'a [u8]> {
        let i = (0..self.pairs).find(|&i| self.tag(i) == tag)?;
        let end = if i + 1 < self.pairs { self.offset(i + 1) } else { self.values.len() };
        self.values.get(self.offset(i)..end)
    }
}

/// A value that is exactly one uint32.
pub fn u32_value(value: &[u8]) -> Option<u32> {
    (value.len() == 4).then(|| word(value, 0)).flatten()
}

/// A value that is exactly one uint64.
pub fn u64_value(value: &[u8]) -> Option<u64> {
    let b: [u8; 8] = value.try_into().ok()?;
    Some(u64::from_le_bytes(b))
}
