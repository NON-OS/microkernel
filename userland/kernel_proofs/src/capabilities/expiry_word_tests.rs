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

//! The expiry word of a token tag (NKA-2026-141 item 4): the material
//! writes no expiry as 0, so a token that expires at 0 is never signed and
//! never verifies, and no tag stands for both.

use super::token::{sign_token, test_key, verify_token};
use super::{Capability, CapabilityToken};

fn token(expires_at_ms: Option<u64>) -> CapabilityToken {
    let mut t = CapabilityToken::with_caps(&[Capability::IPC]);
    t.expires_at_ms = expires_at_ms;
    t.nonce = 7;
    t
}

#[test]
fn a_token_that_expires_at_zero_is_never_signed() {
    test_key();
    let mut t = token(Some(0));
    assert!(sign_token(&mut t).is_err());
    assert_eq!(t.signature, [0u8; 64]);
}

#[test]
fn the_tag_of_a_token_without_expiry_does_not_verify_at_zero() {
    test_key();
    let mut never = token(None);
    sign_token(&mut never).expect("signing key set");
    assert!(verify_token(&never));
    let mut zero = never.clone();
    zero.expires_at_ms = Some(0);
    assert!(!verify_token(&zero));
}

#[test]
fn every_other_expiry_signs_verifies_and_has_its_own_tag() {
    test_key();
    let mut tags = [[0u8; 64]; 4];
    for (i, exp) in [None, Some(1), Some(2), Some(u64::MAX)].into_iter().enumerate() {
        let mut t = token(exp);
        sign_token(&mut t).expect("signing key set");
        assert!(verify_token(&t), "{exp:?}");
        tags[i] = t.signature;
    }
    for i in 0..tags.len() {
        for j in i + 1..tags.len() {
            assert_ne!(tags[i], tags[j], "{i} {j}");
        }
    }
}
