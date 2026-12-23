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

/* The sfnt table directory a face is parsed only past: a TrueType or CFF
 * flavor, between one and MAX_TABLES tables, the directory inside the face
 * and every table inside the face behind it. */

/// The most tables a face may name; a full OpenType face has some thirty.
pub(super) const MAX_TABLES: usize = 64;
const HEADER: usize = 12;
const RECORD: usize = 16;

pub(super) fn fits(face: &[u8]) -> bool {
    let (Some(flavor), Some(num)) = (face.get(..4), face.get(4..6)) else { return false };
    if !matches!(flavor, [0, 1, 0, 0] | b"OTTO" | b"true") {
        return false;
    }
    let num = usize::from(u16::from_be_bytes([num[0], num[1]]));
    if num == 0 || num > MAX_TABLES {
        return false;
    }
    let dir_end = HEADER + num * RECORD;
    let Some(dir) = face.get(HEADER..dir_end) else { return false };
    dir.chunks_exact(RECORD).all(|r| {
        let offset = u64::from(u32::from_be_bytes([r[8], r[9], r[10], r[11]]));
        let length = u64::from(u32::from_be_bytes([r[12], r[13], r[14], r[15]]));
        offset >= dir_end as u64 && offset + length <= face.len() as u64
    })
}
