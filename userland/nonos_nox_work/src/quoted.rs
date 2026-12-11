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
//! What the machine bond register and reattest take from a NØNOS attest
//! document (NONOSATT v6): the TPMS_ATTEST the TPM signed, kept byte for
//! byte; r and s from its TPMT_SIGNATURE; the point of the attestation key; and
//! the registry root, release set and DMA posture the quote extraData
//! folds (nonos.attest.bind.v4, docs/nsh/nonosatt-v6.md). The document
//! own parser hands these fields over; this only reshapes them, refusing
//! any signature that is not ECDSA over SHA-256 with scalars of at most 32
//! bytes.

use alloc::vec::Vec;

use crate::bond_calls::BondPosture;

/// TPM_ALG_ECDSA and TPM_ALG_SHA256 (TPM 2.0 Library, Part 2, table 9).
const ALG_ECDSA: u16 = 0x0018;
const ALG_SHA256: u16 = 0x000B;

/// The document fields the bond register needs, as its parser reads them.
pub struct DocFields<'a> {
    pub attest: &'a [u8],
    pub signature: &'a [u8],
    pub ak_public: &'a [u8; 64],
    pub posture: BondPosture,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Quoted {
    pub quote: Vec<u8>,
    pub sig_r: [u8; 32],
    pub sig_s: [u8; 32],
    pub ak_x: [u8; 32],
    pub ak_y: [u8; 32],
    pub posture: BondPosture,
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*b.get(at)?, *b.get(at + 1)?]))
}

/// A TPM2B scalar at `at`, left-padded to 32 bytes, and where it ends.
fn scalar(b: &[u8], at: usize) -> Option<([u8; 32], usize)> {
    let n = usize::from(u16_at(b, at)?);
    let bytes = b.get(at + 2..at + 2 + n).filter(|_| (1..=32).contains(&n))?;
    let mut out = [0u8; 32];
    out[32 - n..].copy_from_slice(bytes);
    Some((out, at + 2 + n))
}

/// r and s of an ECDSA/SHA-256 TPMT_SIGNATURE, which must end with s.
pub fn signature_rs(sig: &[u8]) -> Option<([u8; 32], [u8; 32])> {
    if u16_at(sig, 0)? != ALG_ECDSA || u16_at(sig, 2)? != ALG_SHA256 {
        return None;
    }
    let (r, at) = scalar(sig, 4)?;
    let (s, end) = scalar(sig, at)?;
    (end == sig.len()).then_some((r, s))
}

impl Quoted {
    pub fn of(d: &DocFields<'_>) -> Option<Quoted> {
        let (sig_r, sig_s) = signature_rs(d.signature)?;
        let ak_x = d.ak_public[..32].try_into().ok()?;
        let ak_y = d.ak_public[32..].try_into().ok()?;
        let (quote, posture) = (d.attest.to_vec(), d.posture);
        (!quote.is_empty()).then_some(Quoted { quote, sig_r, sig_s, ak_x, ak_y, posture })
    }
}
