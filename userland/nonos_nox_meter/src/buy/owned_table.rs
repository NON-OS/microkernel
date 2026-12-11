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
//! The plain form of the bought file, sealed by the capsule under the bound
//! root: "NXBT" | version u16 = 1 | n u16 | MAX_OWNED slots of OWNED_LEN,
//! the first n used and every byte of the rest zero. Fixed length, since
//! the store replaces a kept record only at its own length.

use alloc::vec::Vec;

use super::owned::{Owned, OWNED_LEN};

pub const MAX_OWNED: usize = 64;
pub const OWNED_FILE_LEN: usize = 8 + MAX_OWNED * OWNED_LEN;
const MAGIC: [u8; 4] = *b"NXBT";
const VERSION: u16 = 1;

pub fn encode_owned(all: &[Owned]) -> Option<Vec<u8>> {
    if all.len() > MAX_OWNED {
        return None;
    }
    let mut out = Vec::with_capacity(OWNED_FILE_LEN);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&(all.len() as u16).to_le_bytes());
    all.iter().for_each(|o| o.encode(&mut out));
    out.resize(OWNED_FILE_LEN, 0);
    Some(out)
}

pub fn decode_owned(b: &[u8]) -> Option<Vec<Owned>> {
    if b.len() != OWNED_FILE_LEN || b[..4] != MAGIC || b[4..6] != VERSION.to_le_bytes() {
        return None;
    }
    let n = u16::from_le_bytes([b[6], b[7]]) as usize;
    if n > MAX_OWNED || b[8 + n * OWNED_LEN..].iter().any(|x| *x != 0) {
        return None;
    }
    b[8..8 + n * OWNED_LEN].chunks(OWNED_LEN).map(Owned::decode).collect()
}
