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

//! net.nym's in-capsule ChaCha20 and BLAKE2b against published answers. A
//! wrong cipher is self-consistent and decrypts its own output, so only a
//! vector from outside shows it is the one the other end of a hop runs.

extern crate alloc;
use alloc::vec::Vec;

use crate::crypto::blake2b::Blake2b;
use crate::crypto::chacha20::ChaCha20;

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).filter_map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn keystream(key: &[u8; 32], nonce: &[u8; 12], len: usize) -> Vec<u8> {
    let mut out = alloc::vec![0u8; len];
    ChaCha20::new(key, nonce).apply(&mut out);
    out
}

// RFC 8439 A.1, test vectors 1 and 2: the zero key and nonce, blocks 0 and 1.
#[test]
fn chacha20_zero_key_blocks_zero_and_one() {
    let ks = keystream(&[0; 32], &[0; 12], 128);
    assert_eq!(ks[..64], hex("76b8e0ada0f13d90405d6ae55386bd28bdd219b8a08ded1aa836efcc8b770dc7da41597c5157488d7724e03fb8d84a376a43b8f41518a11cc387b669b2ee6586"));
    assert_eq!(ks[64..], hex("9f07e7be5551387a98ba977c732d080dcb0f29a048e3656912c6533e32ee7aed29b721769ce64e43d57133b074d839d531ed1f28510afb45ace10a1f4b794d6f"));
}

// The RFC 8439 2.4.2 key, nonce and text, from block zero as LIONESS runs
// it: two full blocks and a part one in one call.
#[test]
fn chacha20_encrypts_the_rfc_text_from_block_zero() {
    let key: [u8; 32] = core::array::from_fn(|i| i as u8);
    let nonce = [0, 0, 0, 0, 0, 0, 0, 0x4a, 0, 0, 0, 0];
    let mut text = b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.".to_vec();
    ChaCha20::new(&key, &nonce).apply(&mut text);
    assert_eq!(text, hex("e3647a29ded31528ef56bac70f7a7ac3b735c7444da42d99823ef9938c8ebfdcf05bb71a822c62981aa1ea608f47933f2ed755b62d9312ae72037674f3e93e244c2328d32f75bcc15bb7574fde0c6fcdf87b7aa25b5972970c2ae6cced86a10be9496fc61c407dfdc01510ed8f4eb35d0d62"));
    ChaCha20::new(&key, &nonce).apply(&mut text);
    assert_eq!(&text[..9], b"Ladies an");
}

fn blake2b(key: &[u8], out_len: usize, pieces: &[&[u8]]) -> Vec<u8> {
    let mut h = Blake2b::new_keyed(key, out_len);
    for p in pieces {
        h.update(p);
    }
    let mut out = alloc::vec![0u8; out_len];
    h.finalize(&mut out);
    out
}

// RFC 7693 Appendix A, and the empty message.
#[test]
fn blake2b_512_of_abc_and_of_nothing() {
    assert_eq!(blake2b(&[], 64, &[b"abc"]), hex("ba80a53f981c4d0d6a2797b69f12f6e94c212f14685ac4b74b12bb6fdbffa2d17d87c5392aab792dc252d5de4533cc9518d38aa8dbf1925ab92386edd4009923"));
    assert_eq!(blake2b(&[], 64, &[]), hex("786a02f742015903c6c6fd852552d272912f4740e15847618a86e217f71f5419d25e1031afee585313896444934eb04b903a685b1448b755d56f701afe9be2ce"));
}

// The keyed answers of the BLAKE2 reference (key 00..3f, input 00..len-1),
// at the lengths either side of a block where the last block is the
// one a hasher most often finishes wrongly.
#[test]
fn blake2b_keyed_at_the_block_edges() {
    let key: Vec<u8> = (0..64).collect();
    let input: Vec<u8> = (0..=255).collect();
    for (len, want) in [
        (0, "10ebb67700b1868efb4417987acf4690ae9d972fb7a590c2f02871799aaa4786b5e996e8f0f4eb981fc214b005f42d2ff4233499391653df7aefcbc13fc51568"),
        (1, "961f6dd1e4dd30f63901690c512e78e4b45e4742ed197c3c5e45c549fd25f2e4187b0bc9fe30492b16b0d0bc4ef9b0f34c7003fac09a5ef1532e69430234cebd"),
        (127, "76d2d819c92bce55fa8e092ab1bf9b9eab237a25267986cacf2b8ee14d214d730dc9a5aa2d7b596e86a1fd8fa0804c77402d2fcd45083688b218b1cdfa0dcbcb"),
        (128, "72065ee4dd91c2d8509fa1fc28a37c7fc9fa7d5b3f8ad3d0d7a25626b57b1b44788d4caf806290425f9890a3a2a35a905ab4b37acfd0da6e4517b2525c9651e4"),
        (129, "64475dfe7600d7171bea0b394e27c9b00d8e74dd1e416a79473682ad3dfdbb706631558055cfc8a40e07bd015a4540dcdea15883cbbf31412df1de1cd4152b91"),
        (255, "142709d62e28fcccd0af97fad0f8465b971e82201dc51070faa0372aa43e92484be1c1e73ba10906d5d1853db6a4106e0a7bf9800d373d6dee2d46d62ef2a461"),
    ] {
        let data = &input[..len];
        assert_eq!(blake2b(&key, 64, &[data]), hex(want), "{len} bytes whole");
        let (a, b) = data.split_at(len / 3);
        assert_eq!(blake2b(&key, 64, &[a, b]), hex(want), "{len} bytes in two");
    }
}

// The output length is a parameter of the hash, not a cut of the 64 bytes.
#[test]
fn blake2b_256_is_its_own_hash() {
    assert_eq!(
        blake2b(&[], 32, &[b"abc"]),
        hex("bddd813c634239723171ef3fee98579b94964e3bb1cb3e427262c8c068d52319")
    );
    let key: Vec<u8> = (0..32).collect();
    assert_eq!(
        blake2b(&key, 32, &[b"abc"]),
        hex("d63a32d3e44738d7907f964316c241adaba0abfeabc32349677578a15a203f7f")
    );
}
