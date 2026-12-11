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

//! The bytes of the header, as header.rs reads them. The signatures past the
//! signed part are left zero: signing is its own step, with the key of the drive.

use crate::header::Header;
use crate::layout::*;

pub fn encode(h: &Header) -> [u8; HEADER_BYTES] {
    let mut b = [0u8; HEADER_BYTES];
    b[..8].copy_from_slice(&MAGIC);
    b[8..12].copy_from_slice(&VERSION.to_le_bytes());
    b[12..16].copy_from_slice(&(h.role as u32).to_le_bytes());
    b[16..20].copy_from_slice(&(CHUNK_BYTES as u32).to_le_bytes());
    b[20..24].copy_from_slice(&(GROUP_CHUNKS as u32).to_le_bytes());
    let fields = [
        h.table_off,
        h.table_bytes,
        h.groups_off,
        h.groups,
        h.digests_off,
        h.data_off,
        h.data_bytes,
        h.image_bytes,
    ];
    for (i, v) in fields.iter().enumerate() {
        b[24 + i * 8..32 + i * 8].copy_from_slice(&v.to_le_bytes());
    }
    b[88..120].copy_from_slice(&h.table_digest);
    b[120..152].copy_from_slice(&h.groups_digest);
    b[152..184].copy_from_slice(&h.label);
    b[DOMAIN_AT..DOMAIN_AT + DOMAIN.len()].copy_from_slice(&DOMAIN);
    b[SERIAL_AT..SERIAL_AT + 8].copy_from_slice(&h.serial.to_le_bytes());
    b
}
