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

//! The update sequence of an MFT or index record: the last two bytes of
//! each 512-byte stride were replaced on disk by a sequence number, kept in
//! an array in the header. A stride whose bytes do not hold that number was
//! torn in the write, and the record is refused.

use crate::le::u16_at;
use crate::FsError;

pub(super) fn apply(rec: &mut [u8], magic: &[u8; 4]) -> Result<(), FsError> {
    if rec.len() < 512 || &rec[..4] != magic {
        return Err(FsError::Corrupt("record magic"));
    }
    let (at, count) = (u16_at(rec, 4) as usize, u16_at(rec, 6) as usize);
    let strides = rec.len() / 512;
    if count != strides + 1 || at % 2 != 0 || at + 2 * count > rec.len().min(512) - 2 {
        return Err(FsError::Corrupt("update sequence"));
    }
    let usn = [rec[at], rec[at + 1]];
    for i in 0..strides {
        let end = (i + 1) * 512 - 2;
        if rec[end..end + 2] != usn {
            return Err(FsError::Corrupt("torn record"));
        }
        let fix = at + 2 * (i + 1);
        rec[end] = rec[fix];
        rec[end + 1] = rec[fix + 1];
    }
    Ok(())
}
