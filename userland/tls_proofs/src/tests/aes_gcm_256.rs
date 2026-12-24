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

//! AES-GCM with a 32-byte key, as TLS_AES_256_GCM_SHA384 seals records,
//! against the AES-256 test cases 13, 14 and 16 of the GCM specification
//! (McGrew and Viega), and with a 16-byte key against its cases 1 and 2,
//! which the same cipher must still give.

use crate::aes_gcm::{open, seal};

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

#[test]
fn aes_256_gcm_matches_test_cases_13_and_14() {
    let key = [0u8; 32];
    let iv = [0u8; 12];
    assert_eq!(seal(&key, &iv, &[], &[]).unwrap(), hex("530f8afbc74536b9a963b4f1c4cb738b"));
    let one = seal(&key, &iv, &[], &[0u8; 16]).unwrap();
    assert_eq!(one, hex("cea7403d4d606b6e074ec5d3baf39d18d0d1c8a799996bf0265b98b5d48ab919"));
    assert_eq!(open(&key, &iv, &[], &one).unwrap(), [0u8; 16]);
}

// A key with every byte set, a 60-byte message and additional data: every
// round key and the partial last block are exercised.
#[test]
fn aes_256_gcm_matches_test_case_16() {
    let key = hex("feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308");
    let iv: [u8; 12] = hex("cafebabefacedbaddecaf888").try_into().unwrap();
    let aad = hex("feedfacedeadbeeffeedfacedeadbeefabaddad2");
    let p = hex(concat!(
        "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a72",
        "1c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39"
    ));
    let want = hex(concat!(
        "522dc1f099567d07f47f37a32a84427d643a8cdcbfe5c0c97598a2bd2555d1aa",
        "8cb08e48590dbb3da7b08b1056828838c5f61e6393ba7a0abcc9f662",
        "76fc6ece0f4e1768cddf8853bb2d551b"
    ));
    assert_eq!(seal(&key, &iv, &aad, &p).unwrap(), want);
    assert_eq!(open(&key, &iv, &aad, &want).unwrap(), p);
}

#[test]
fn a_changed_byte_or_a_wrong_key_does_not_open() {
    let key = [7u8; 32];
    let iv = [9u8; 12];
    let sealed = seal(&key, &iv, b"head", b"a record body").unwrap();
    assert_eq!(open(&key, &iv, b"head", &sealed).unwrap(), b"a record body");
    for i in 0..sealed.len() {
        let mut bad = sealed.clone();
        bad[i] ^= 1;
        assert!(open(&key, &iv, b"head", &bad).is_none(), "byte {i}");
    }
    assert!(open(&[8u8; 32], &iv, b"head", &sealed).is_none());
    assert!(open(&key, &iv, b"hea", &sealed).is_none());
    // The 128-bit key of the same bytes is another cipher, and opens nothing.
    assert!(open(&key[..16], &iv, b"head", &sealed).is_none());
}

#[test]
fn only_16_and_32_byte_keys_are_taken() {
    for len in [0, 15, 17, 24, 31, 33] {
        assert!(seal(&vec![1u8; len], &[0u8; 12], &[], b"x").is_none(), "{len}");
        assert!(open(&vec![1u8; len], &[0u8; 12], &[], &[0u8; 17]).is_none(), "{len}");
    }
}

#[test]
fn aes_128_gcm_still_matches_test_cases_1_and_2() {
    let key = [0u8; 16];
    let iv = [0u8; 12];
    assert_eq!(seal(&key, &iv, &[], &[]).unwrap(), hex("58e2fccefa7e3061367f1d57a4e7455a"));
    let one = seal(&key, &iv, &[], &[0u8; 16]).unwrap();
    assert_eq!(one, hex("0388dace60b6a392f328c2b971b2fe78ab6e47d42cec13bdf53a67b21257bddf"));
}
