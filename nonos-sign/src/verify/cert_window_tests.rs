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

//! The trust-anchor key window and the window of the certificate, at their
//! boundaries (NKA-2026-157). No key material and no signature: the window
//! is decided before any signature is checked, and an empty list of required
//! algorithms leaves verify_cert nothing after it.

use super::{key_in_window, verify_cert};
use crate::algs::AlgId;
use crate::error::SignError;
use crate::verify::decoded::{DecodedCert, DecodedTaKey, DecodedTaPolicy};

fn key(from: u64, until: u64) -> DecodedTaKey {
    DecodedTaKey { alg: AlgId::Ed25519, pubkey: vec![0; 32], valid_from_ms: from, valid_until_ms: until }
}

#[test]
fn a_key_is_in_its_window_from_its_start_until_just_before_its_end() {
    let k = key(1_000, 2_000);
    assert!(!key_in_window(&k, Some(999)), "not yet valid");
    assert!(key_in_window(&k, Some(1_000)), "valid from its start");
    assert!(key_in_window(&k, Some(1_999)), "valid just before its end");
    assert!(!key_in_window(&k, Some(2_000)), "expired at its end");
    assert!(!key_in_window(&k, Some(u64::MAX)), "expired long after");
    assert!(key_in_window(&k, None), "no clock: the window is not applied");
}

#[test]
fn valid_until_zero_is_no_expiry_but_the_start_still_holds() {
    let k = key(1_000, 0);
    assert!(key_in_window(&k, Some(u64::MAX)), "no expiry");
    assert!(key_in_window(&k, Some(1_000)));
    assert!(!key_in_window(&k, Some(999)), "not yet valid, whatever the end");
}

fn cert(from: u64, until: u64) -> DecodedCert {
    DecodedCert {
        cert_serial: 1,
        nonos_id: [0; 32],
        namespace_globs: vec![],
        allowed_caps_ceiling: 0,
        valid_from_ms: from,
        valid_until_ms: until,
        trust_anchor_epoch: 1,
        publisher_keys: vec![],
        trust_anchor_signatures: vec![],
        signed_region_len: 0,
    }
}

fn policy() -> DecodedTaPolicy {
    DecodedTaPolicy {
        epoch: 1,
        keys: vec![],
        revoked_cert_serials: vec![],
        revoked_nonos_ids: vec![],
        revoked_publisher_key_ids: vec![],
        flags: 0,
    }
}

#[test]
fn a_certificate_is_valid_from_its_start_until_just_before_its_end() {
    let c = cert(1_000, 2_000);
    let at = |t| verify_cert(&c, &[], &policy(), &[], Some(t));
    assert!(matches!(at(999), Err(SignError::VerifyNotYetValid)));
    assert!(at(1_000).is_ok(), "valid from its start");
    assert!(at(1_999).is_ok(), "valid just before its end");
    assert!(matches!(at(2_000), Err(SignError::VerifyExpired)));
}
