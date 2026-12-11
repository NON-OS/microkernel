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

//! A data drive the two signatures of the header, an ed25519 and an ML-DSA-65 over
//! its signed part, each by a key of the baked trust anchor that signs
//! capsules (nonos_pkg_drive sig.rs is the same rule for readers). Both
//! are required.

use crate::crypto::asymmetric::alg_id::AlgId;
use crate::security::admission_cache::signature;
use crate::security::nonos_trust_anchor::{decode, BAKED_TRUST_ANCHOR_POLICY};

use super::header_rule::{ED25519_AT, ED25519_BYTES, HEADER_BYTES, MLDSA65_AT, MLDSA65_BYTES, SIGNED_BYTES};

pub(super) fn signed_by_anchor(block: &[u8; HEADER_BYTES]) -> bool {
    let Ok(anchor) = decode(BAKED_TRUST_ANCHOR_POLICY) else { return false };
    let signed = &block[..SIGNED_BYTES];
    let sigs = [
        (AlgId::Ed25519, &block[ED25519_AT..ED25519_AT + ED25519_BYTES]),
        (AlgId::MlDsa65, &block[MLDSA65_AT..MLDSA65_AT + MLDSA65_BYTES]),
    ];
    sigs.iter().all(|&(alg, sig)| {
        anchor.keys_for(alg).any(|k| signature(alg, k.pubkey_bytes(), signed, sig) == Ok(true))
    })
}
