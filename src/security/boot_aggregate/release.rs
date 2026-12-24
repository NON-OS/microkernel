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

//! The release root of the boot aggregate: a release kernel passes the
//! aggregate only when the slot it carries holds a record signed by both keys
//! of its trust anchor for the root built in, the manifests it measured and
//! the anchor's epoch (signed.rs). The slot is written into the kernel ELF
//! after the compile by `nonos-stark-enroll aggregate-root install`, so it is
//! read as the image holds it, never as the compiler saw it.

use alloc::vec::Vec;

use crate::crypto::asymmetric::alg_id::{verify, AlgId};
use crate::crypto::hash::blake3::blake3_hash;
use crate::security::nonos_trust_anchor::{decode, BAKED_TRUST_ANCHOR_POLICY};

use super::check::measure_manifests;
use super::rule::{Refusal, Verdict};
use super::signed::{self, SignedRefusal, SLOT_LEN};

#[used]
#[link_section = ".rodata.nonos_aggregate_signed"]
static SLOT: [u8; SLOT_LEN] = signed::unsigned_slot();

fn slot() -> [u8; SLOT_LEN] {
    // SAFETY: SLOT is a static of the image, aligned and initialised; the
    // read is volatile so the bytes install wrote are the ones judged.
    unsafe { core::ptr::read_volatile(&SLOT) }
}

/// The program set of `measured` (signed.rs).
pub(super) fn program_set(measured: &[[u8; 32]]) -> [u8; 32] {
    let mut bytes = Vec::new();
    signed::set_input(measured, &mut |b| bytes.extend_from_slice(b));
    blake3_hash(&bytes)
}

/// `verdict` of the aggregate, refused when it passed but its root is not
/// signed for this kernel's manifests by its trust anchor.
pub(super) fn judge(verdict: Verdict, manifests: &[&[u8]], root: Option<[u8; 32]>) -> Verdict {
    if !matches!(verdict, Verdict::Passed { .. }) {
        return verdict;
    }
    match signed_root(manifests, root) {
        Ok(()) => verdict,
        Err(why) => Verdict::Refused(Refusal::Release(why)),
    }
}

fn signed_root(manifests: &[&[u8]], root: Option<[u8; 32]>) -> Result<(), SignedRefusal> {
    let slot = slot();
    let s = signed::split(&slot)?;
    let root = root.ok_or(SignedRefusal::Root)?;
    let anchor = decode(BAKED_TRUST_ANCHOR_POLICY).map_err(|_| SignedRefusal::Signature)?;
    let set = program_set(&measure_manifests(manifests));
    signed::judge(s.record, &root, &set, anchor.trust_anchor_epoch)?;
    let by_anchor = |alg: AlgId, sig: &[u8]| {
        anchor.keys_for(alg).any(|k| verify(alg, k.pubkey_bytes(), s.record, sig) == Ok(true))
    };
    if by_anchor(AlgId::Ed25519, s.ed25519) && by_anchor(AlgId::MlDsa65, s.mldsa65) {
        Ok(())
    } else {
        Err(SignedRefusal::Signature)
    }
}
