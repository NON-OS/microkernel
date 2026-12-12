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

//! RLP of byte strings and lists, enough to write a block header.

use alloc::vec::Vec;

/// A byte string: itself when one byte below 128, else length then bytes.
pub fn rlp_string(b: &[u8]) -> Vec<u8> {
    match b {
        [one] if *one < 0x80 => b.to_vec(),
        _ => with_prefix(b, 0x80),
    }
}

/// A list of items each already RLP.
pub fn rlp_list(items: &[Vec<u8>]) -> Vec<u8> {
    with_prefix(&items.concat(), 0xc0)
}

fn with_prefix(body: &[u8], base: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len().saturating_add(9));
    match u8::try_from(body.len()) {
        Ok(n) if n < 56 => out.push(base.wrapping_add(n)),
        _ => {
            let len = (body.len() as u64).to_be_bytes();
            let first = len.iter().position(|b| *b != 0).unwrap_or(7);
            let size = len.get(first..).unwrap_or(&[]);
            out.push(base.wrapping_add(55).wrapping_add(size.len() as u8));
            out.extend_from_slice(size);
        }
    }
    out.extend_from_slice(body);
    out
}
