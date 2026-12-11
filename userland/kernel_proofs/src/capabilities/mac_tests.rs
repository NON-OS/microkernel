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

//! The token MAC, `mac64`, held to the upstream blake3 crate: one keyed hash
//! of the material read to 64 bytes, its first half the plain keyed hash;
//! every flipped material bit and another key change the tag.

use super::token::material::mac64;
use crate::crypto::blake3_keyed_hash;

const KEY: [u8; 32] = [0x5a; 32];

fn material() -> [u8; 128] {
    core::array::from_fn(|i| (i as u8).wrapping_mul(37).wrapping_add(11))
}

#[test]
fn the_tag_is_upstream_keyed_blake3_read_to_64_bytes() {
    let m = material();
    let mut want = [0u8; 64];
    blake3::Hasher::new_keyed(&KEY).update(&m).finalize_xof().fill(&mut want);
    let tag = mac64(&KEY, &m);
    assert_eq!(tag, want);
    assert_eq!(tag[..32], blake3_keyed_hash(&KEY, &m));
}

#[test]
fn every_material_bit_and_the_key_change_the_tag() {
    let m = material();
    let tag = mac64(&KEY, &m);
    for bit in 0..m.len() * 8 {
        let mut f = m;
        f[bit / 8] ^= 1 << (bit % 8);
        assert_ne!(mac64(&KEY, &f), tag, "bit {bit}");
    }
    assert_ne!(mac64(&[0xa5; 32], &m), tag);
}
