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

//! Every OAEP ciphertext decrypts to its own message, and a malformed one is
//! refused (NKA-2026-075). The decrypt widened its 0xFF masks to 255, never
//! set its separator flag and called bytes from 0x81 up non-zero, so it
//! returned the wrong plaintext for every message and checked no padding.

use crate::crypto::asymmetric::rsa::{oaep_decrypt, oaep_encrypt};
use crate::keygen_tests::TURN;
use crate::rsa_fixture::key;

#[test]
fn every_message_comes_back_whole() {
    let _turn = TURN.lock().unwrap_or_else(|p| p.into_inner());
    let (pk, sk) = key();
    for len in [0usize, 1, 2, 16, 31, 32, 33, 60, 61] {
        let msg: Vec<u8> = (0..len).map(|i| (i * 37 + 0x81) as u8).collect();
        let c = oaep_encrypt(&pk, &msg).expect("encrypts");
        assert_eq!(oaep_decrypt(&sk, &c).as_deref(), Ok(msg.as_slice()), "length {len}");
    }
}

#[test]
fn an_altered_or_out_of_range_ciphertext_is_refused() {
    let _turn = TURN.lock().unwrap_or_else(|p| p.into_inner());
    let (pk, sk) = key();
    let c = oaep_encrypt(&pk, b"nsh").expect("encrypts");
    for at in [0usize, 1, 64, c.len() - 1] {
        let mut bad = c.clone();
        bad[at] ^= 0x40;
        assert!(oaep_decrypt(&sk, &bad).is_err(), "byte {at} altered");
    }
    let n = sk.n.to_bytes_be();
    assert!(oaep_decrypt(&sk, &n).is_err(), "c = n");
    assert!(oaep_decrypt(&sk, &[0xFF; 128]).is_err(), "c > n");
}
