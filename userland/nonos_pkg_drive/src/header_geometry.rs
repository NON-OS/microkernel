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

//! The regions of the header: aligned, in order, apart, and the image ending
//! where the data does, with one group for every 2048 chunks.

use crate::error::Error;
use crate::header::{Header, TABLE_MAX};
use crate::layout::*;

impl Header {
    /// Every region aligned, in order, apart, and the image ending where
    /// the data does.
    pub(crate) fn geometry(&self) -> Result<(), Error> {
        let aligned = [self.table_off, self.groups_off, self.digests_off, self.data_off]
            .iter()
            .all(|o| o % ALIGN == 0);
        let digests = self.chunks().checked_mul(DIGEST_BYTES as u64);
        let ok = aligned
            && self.groups == groups(self.chunks())
            && self.table_off >= HEADER_BYTES as u64
            && (TABLE_HEAD_BYTES as u64..=TABLE_MAX).contains(&self.table_bytes)
            && after(self.table_off, self.table_bytes, self.groups_off)
            && after(self.groups_off, self.groups * DIGEST_BYTES as u64, self.digests_off)
            && digests.is_some_and(|d| after(self.digests_off, d, self.data_off))
            && self.data_off.checked_add(self.data_bytes) == Some(self.image_bytes);
        if ok { Ok(()) } else { Err(Error::Geometry) }
    }

}

/// `off + len` ends at or before `next`, without overflow.
fn after(off: u64, len: u64, next: u64) -> bool {
    off.checked_add(len).is_some_and(|end| end <= next)
}
