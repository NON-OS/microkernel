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

//! The sync aggregate check: the keys of the members whose bit is set,
//! added, must verify the signature over the signing root, and at least two
//! thirds of the committee must have signed. A light client that took any
//! one signer would follow a header a small minority vouched for.

use bls12_381::hash_to_curve::{ExpandMsgXmd, HashToCurve};
use bls12_381::{pairing, G1Affine, G1Projective, G2Affine, G2Projective};

use crate::committee::{SyncCommittee, COMMITTEE};
use crate::error::LightError;

/// The proof of possession scheme Ethereum signs with, keys in G1.
const DST: &[u8] = b"BLS_SIG_BLS12381G2_XMD:SHA-256_SSWU_RO_POP_";

/// Signers needed: two thirds of the committee, rounded up.
pub const QUORUM: usize = COMMITTEE.saturating_mul(2).div_ceil(3);

pub fn verify(
    committee: &SyncCommittee,
    bits: &[u8; COMMITTEE / 8],
    signature: &[u8; 96],
    signing_root: &[u8; 32],
) -> Result<(), LightError> {
    let mut sum = G1Projective::identity();
    let mut signers = 0usize;
    for (i, key) in committee.pubkeys.iter().enumerate() {
        let byte = bits.get(i / 8).copied().unwrap_or(0);
        if byte >> (i % 8) & 1 == 0 {
            continue;
        }
        let point =
            Option::<G1Affine>::from(G1Affine::from_compressed(key)).ok_or(LightError::Key)?;
        if bool::from(point.is_identity()) {
            return Err(LightError::Key);
        }
        sum = sum.add_mixed(&point);
        signers = signers.saturating_add(1);
    }
    if signers < QUORUM {
        return Err(LightError::Quorum);
    }
    let sig = Option::<G2Affine>::from(G2Affine::from_compressed(signature))
        .ok_or(LightError::Signature)?;
    let message =
        <G2Projective as HashToCurve<ExpandMsgXmd<sha2::Sha256>>>::hash_to_curve(signing_root, DST);
    let left = pairing(&G1Affine::from(sum), &G2Affine::from(message));
    if left == pairing(&G1Affine::generator(), &sig) {
        Ok(())
    } else {
        Err(LightError::Signature)
    }
}
