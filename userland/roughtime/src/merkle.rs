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

//! The Merkle check of RFC 10049 section 5.3.1: the root
//! the request packet and the PATH and INDX of an answer lead to, so a
//! signed root proves this request was among those the server answered.

use nonos_hash::Sha512;

/// Section 5.2.4: no path holds more than 32 hashes.
pub const MAX_PATH: usize = 32;

fn hash(prefix: u8, a: &[u8], b: &[u8]) -> [u8; 32] {
    let mut h = Sha512::new();
    h.update(&[prefix]);
    h.update(a);
    h.update(b);
    let mut out = [0u8; 32];
    out.copy_from_slice(&h.finalize()[..32]);
    out
}

/// The root, or none for a path that is not whole hashes, is too long, or
/// leaves bits of the index unused.
pub fn root(request: &[u8], path: &[u8], index: u32) -> Option<[u8; 32]> {
    if path.len() % 32 != 0 || path.len() / 32 > MAX_PATH {
        return None;
    }
    let mut h = hash(0x00, request, &[]);
    let mut bits = index;
    for node in path.chunks(32) {
        h = if bits & 1 == 0 { hash(0x01, &h, node) } else { hash(0x01, node, &h) };
        bits >>= 1;
    }
    (bits == 0).then_some(h)
}
