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

//! The file of a fixed phrase, password and salt, byte for byte, against
//! a vector made outside this code: the key by the reference Argon2 (its C
//! library, version 0x13, associated data as here), the rest by another
//! ChaCha20-Poly1305 than nonos_seal's.

use super::{hex, salt, words, PASSWORD, TEST};
use crate::seal::{key, DOMAIN};

const KEY: &str = "afc054c44e339a5d77bbc0ba1ec0738beacbcb52935c33ab9e4b05ab72e5fa80";
const FILE: &str =
    "4e42414b01000001000301000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f5a5a5a5a4b\
510000bb00576db6f9dab2d441af4d217473fe8ae97952bac93fafc392bc3e60924e0c0ee9d5cbb78740ee9702dd3f5e\
8ab0fda9652526a673fe2b164a040747c6349960318eac34d20f0a24ab8321e40e45b792d225474255c5b280a949c735\
e962e0c5bdf49280d38c95c46f233f868f14cbe1558150d428581c05dfd65c762a7dc0bb69516077de6c8ce1770a6309\
2aee271e64a1378ffa7805dc0bc1dc24324b90dd1664e3a4607df084c8be3225089b4b3e341ff48cd013a8fec5cf74a1\
65e537894ce761293c71a417d9eaeab6";

#[test]
fn a_save_matches_the_outside_vector_and_opens_again() {
    let k = key(PASSWORD, &salt(0), TEST, &mut || {}).unwrap();
    assert_eq!(k.as_slice(), hex(KEY).as_slice(), "the key, as the reference Argon2 gives it");
    assert_eq!(DOMAIN, b"NONOS wallet backup v1 key");
    let file = super::file(0);
    assert_eq!(file, hex(FILE), "the whole file");
    let mut out = [0u8; 512];
    let n = crate::open(&file, PASSWORD, &mut out, &mut || {}).unwrap();
    assert_eq!(&out[..n], words().as_slice());
}

#[test]
fn a_save_takes_the_bounds_cost_and_the_most_passes() {
    assert_eq!((crate::PARAMS.m_kib, crate::PARAMS.t, crate::PARAMS.p), (65_536, 16, 1));
    assert!(crate::format::PASSES.contains(&crate::PARAMS.t));
}
