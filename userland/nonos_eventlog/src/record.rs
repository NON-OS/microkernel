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
//! The 24 bytes before the body of every record.

use alloc::vec::Vec;

use crate::bytes::Cursor;
use crate::error::LogError;

pub const RECORD_HEAD_LEN: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordHead {
    /// 0 for the first record, one more for each after it.
    pub seq: u64,
    /// Milliseconds since the start of the header; never less than the record
    /// before.
    pub t_ms: u64,
    pub kind: u16,
    /// The producer class (`Source`), so a reader can filter without
    /// knowing every kind.
    pub source: u16,
    pub len: u32,
}

impl RecordHead {
    pub fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_bytes());
    }

    /// The 24 bytes of the head: each field little-endian, in order.
    pub fn to_bytes(&self) -> [u8; RECORD_HEAD_LEN] {
        let mut b = [0u8; RECORD_HEAD_LEN];
        b[0..8].copy_from_slice(&self.seq.to_le_bytes());
        b[8..16].copy_from_slice(&self.t_ms.to_le_bytes());
        b[16..18].copy_from_slice(&self.kind.to_le_bytes());
        b[18..20].copy_from_slice(&self.source.to_le_bytes());
        b[20..24].copy_from_slice(&self.len.to_le_bytes());
        b
    }

    pub fn decode(input: &[u8]) -> Result<RecordHead, LogError> {
        let mut c = Cursor::new(input);
        Ok(RecordHead {
            seq: c.u64()?,
            t_ms: c.u64()?,
            kind: c.u16()?,
            source: c.u16()?,
            len: c.u32()?,
        })
    }
}
