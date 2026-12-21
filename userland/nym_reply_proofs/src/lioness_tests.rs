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

//! net.nym's LIONESS, the wide-block cipher every Sphinx payload is sealed
//! with: one changed bit anywhere in a block changes all of it.

extern crate alloc;
use alloc::vec::Vec;

use crate::crypto::lioness::Lioness;

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).filter_map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn key() -> [u8; 192] {
    core::array::from_fn(|i| (i * 3 % 256) as u8)
}

fn seal(key: &[u8; 192], block: &[u8]) -> Vec<u8> {
    let mut out = block.to_vec();
    assert!(Lioness::new(key).encrypt_block(&mut out).is_ok());
    out
}

/*
 * Answers from a separate build of the same construction (Anderson and
 * Biham's, with ChaCha20 and keyed BLAKE2b-256, split at 32 bytes, keys
 * sliced 32, 64, 32, 64). They pin the wiring: which part of the key goes
 * to which round, and where the block is split.
 */
#[test]
fn encrypt_matches_the_construction_built_separately() {
    let block = |n: usize| (0..n).map(|i| i as u8).collect::<Vec<u8>>();
    assert_eq!(
        seal(&key(), &block(33)),
        hex("d8a468323abf205a9b85fa616878c06c1d3a2d62bdefee75a6e59d4a9e81924e6f")
    );
    assert_eq!(seal(&key(), &block(100)), hex("9870c9972c4d7178b7aaab428e9d398134b4730664286fd7d88bb02ee726afc49c52a7ccbdda654f916a31d81573ba0b91e2157e2b3a0c227f555bef6311e90ce50be79604eb81a4552f1aad0bebe16f48bfcbc92d7a53ea9aa23222780c4cbd951b9e48"));
}

#[test]
fn a_block_of_32_bytes_or_fewer_is_refused_and_left_alone() {
    for len in [0usize, 1, 31, 32] {
        let mut b = alloc::vec![0x77u8; len];
        assert!(Lioness::new(&key()).encrypt_block(&mut b).is_err(), "{len} bytes");
        assert!(b.iter().all(|&x| x == 0x77));
    }
}

// The property a payload tag is stopped by: a flipped bit in either half
// leaves no stretch of the output as it was.
#[test]
fn any_flipped_bit_changes_both_halves() {
    let plain: Vec<u8> = (0..256).map(|i| (i * 5) as u8).collect();
    let base = seal(&key(), &plain);
    for at in [0usize, 31, 32, 100, 255] {
        let mut p = plain.clone();
        p[at] ^= 1;
        let c = seal(&key(), &p);
        let same = |r: core::ops::Range<usize>| r.clone().filter(|&i| c[i] == base[i]).count();
        assert!(same(0..32) < 4, "left half after bit {at}");
        assert!(same(32..256) < 8, "right half after bit {at}");
    }
}

#[test]
fn each_of_the_four_round_keys_matters() {
    let plain = [0x11u8; 64];
    let base = seal(&key(), &plain);
    for at in [0usize, 32, 96, 128, 191] {
        let mut k = key();
        k[at] ^= 1;
        assert_ne!(seal(&k, &plain), base, "key byte {at}");
    }
}
