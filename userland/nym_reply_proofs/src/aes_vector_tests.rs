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

//! net.nym's in-capsule AES: the FIPS-197 block answers for AES-128 and
//! AES-256, and the counter mode Sphinx keys each hop's header with, against
//! SP 800-38A and at the wrap of its 64-bit counter.

extern crate alloc;
use alloc::vec::Vec;

use crate::crypto::aes::{Aes128, Aes256, Ctr64Be};

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).filter_map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn block(s: &str) -> [u8; 16] {
    let mut b = [0u8; 16];
    b.copy_from_slice(&hex(s));
    b
}

// FIPS-197 Appendix C.1 and C.3.
#[test]
fn aes_128_and_256_give_the_fips_197_answers() {
    let mut b = block("00112233445566778899aabbccddeeff");
    Aes128::new(&core::array::from_fn(|i| i as u8)).encrypt_block(&mut b);
    assert_eq!(b, block("69c4e0d86a7b0430d8cdb78070b4c55a"));
    let mut b = block("00112233445566778899aabbccddeeff");
    Aes256::new(&core::array::from_fn(|i| i as u8)).encrypt_block(&mut b);
    assert_eq!(b, block("8ea2b7ca516745bfeafc49904b496089"));
}

const KEY: &str = "2b7e151628aed2a6abf7158809cf4f3c";

fn ctr(iv: &str) -> Ctr64Be {
    Ctr64Be::new(&block(KEY), &block(iv))
}

// SP 800-38A F.5.1, CTR-AES128 over four blocks.
#[test]
fn counter_mode_gives_the_sp_800_38a_answer() {
    let mut data = hex("6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e5130c81c46a35ce411e5fbc1191a0a52eff69f2445df4f9b17ad2b417be66c3710");
    ctr("f0f1f2f3f4f5f6f7f8f9fafbfcfdfeff").apply(&mut data);
    assert_eq!(data, hex("874d6191b620e3261bef6864990db6ce9806f66b7970fdff8617187bb9fffdff5ae4df3edbd5d35e5b4f09020db03eab1e031dda2fbe03d1792170a0f3009cee"));
}

// The low half wraps to zero and the high half, the nonce prefix, stays.
#[test]
fn the_counter_wraps_within_its_low_64_bits() {
    let mut ks = [0u8; 32];
    ctr("0102030405060708ffffffffffffffff").keystream(&mut ks);
    assert_eq!(ks[..], hex("9bc69d06da9b3335ef60284dcfea4e975dc8d5a6af38131b4e8ba8855e92b30b"));
}

#[test]
fn keystream_is_the_cipher_over_zeros_and_ignores_what_was_there() {
    let iv = "f0f1f2f3f4f5f6f7f8f9fafbfcfdfeff";
    let mut zeros = [0u8; 40];
    ctr(iv).apply(&mut zeros);
    let mut ks = [0xa5u8; 40];
    ctr(iv).keystream(&mut ks);
    assert_eq!(ks, zeros);
}
