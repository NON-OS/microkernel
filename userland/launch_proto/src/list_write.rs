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

//! OP_LAUNCH_LIST's reply, written: a whole list, or "unchanged".

use crate::kind::Entry;
use crate::limits::ENTRIES_MAX;
use crate::read::{label_ok, WireError};

/// A list reply written entry by entry into a buffer.
pub struct ListWriter<'b> {
    out: &'b mut [u8],
    at: usize,
    count: u16,
}

impl<'b> ListWriter<'b> {
    pub fn new(out: &'b mut [u8], generation: u32) -> Result<Self, WireError> {
        if generation == 0 {
            return Err(WireError::Generation);
        }
        let head = out.get_mut(..6).ok_or(WireError::Room)?;
        head[..4].copy_from_slice(&generation.to_le_bytes());
        head[4..6].copy_from_slice(&0u16.to_le_bytes());
        Ok(Self { out, at: 6, count: 0 })
    }

    pub fn push(&mut self, entry: Entry) -> Result<(), WireError> {
        if !label_ok(entry.label) {
            return Err(WireError::Label);
        }
        if self.count as usize >= ENTRIES_MAX {
            return Err(WireError::Count);
        }
        let end = self.at + 3 + entry.label.len();
        let slot = self.out.get_mut(self.at..end).ok_or(WireError::Room)?;
        slot[0] = entry.kind as u8;
        slot[1] = entry.open as u8;
        slot[2] = entry.label.len() as u8;
        slot[3..].copy_from_slice(entry.label);
        self.at = end;
        self.count += 1;
        Ok(())
    }

    /// The reply's length, its count written.
    pub fn finish(self) -> usize {
        self.out[4..6].copy_from_slice(&self.count.to_le_bytes());
        self.at
    }
}
