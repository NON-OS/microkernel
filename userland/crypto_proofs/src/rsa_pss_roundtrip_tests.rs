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

//! Every PSS signature the kernel makes verifies under its key, and none
//! verifies once altered (NKA-2026-074). The verifier tested the low bits of
//! the first octet where RFC 8017 9.1.2 says the leftmost ones, so about
//! half of all valid signatures were refused.

use crate::crypto::asymmetric::rsa::{sign_pss, verify_pss};
use crate::keygen_tests::TURN;
use crate::rsa_fixture::key;

#[test]
fn every_signature_verifies_and_an_altered_one_does_not() {
    let _turn = TURN.lock().unwrap_or_else(|p| p.into_inner());
    let (pk, sk) = key();
    for i in 0u8..24 {
        let msg = [b'm', i];
        let sig = sign_pss(&msg, &sk).expect("signs");
        assert!(verify_pss(&msg, &sig, &pk), "message {i}");
        assert!(!verify_pss(&[b'x', i], &sig, &pk), "another message, {i}");
        let mut bad = sig.clone();
        bad[sig.len() - 1] ^= 1;
        assert!(!verify_pss(&msg, &bad, &pk), "an altered signature, {i}");
    }
}
