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

//! The `MkBootAggregate` record, with no imports beyond the rule and the
//! signed root, for a host test to include.
//!
//! ```text
//! 0       version
//! 1       state: NOT_YET, PASSED, REFUSED, UNPROVEN
//! 2       refusal: 0, or REFUSED_PROOF, REFUSED_COUNT, REFUSED_DIGEST,
//!         REFUSED_MISSING, or for a release kernel REFUSED_UNSIGNED,
//!         REFUSED_SLOT, REFUSED_ROOT, REFUSED_SET, REFUSED_EPOCH,
//!         REFUSED_SIGNATURE (signed.rs)
//! 3       proof profile: 8, the NOX profile of the aggregate verifier of
//!         this tree, not format 8 of an attestation trailer (nox_verify)
//! 4..6    conjectured bits, u16 little-endian
//! 6..8    manifests the kernel measured, u16 little-endian
//! 8..10   the entry refused for its digest, u16 little-endian; else zero
//! 10      root: ROOT_DEV_EMBEDDED, the root built into this kernel, or
//!         ROOT_RELEASE_SIGNED, that root signed by the trust anchor
//! 11      zero
//! 12..16  microseconds measuring the manifests, u32 little-endian
//! 16..20  microseconds verifying the proof, u32 little-endian
//! ```

use super::rule::{Refusal, Verdict};
use super::signed::SignedRefusal;

pub const RECORD_VERSION: u8 = 1;
pub const RECORD_LEN: usize = 20;
pub const NOT_YET: u8 = 0;
pub const PASSED: u8 = 1;
pub const REFUSED: u8 = 2;
pub const UNPROVEN: u8 = 3;
pub const REFUSED_PROOF: u8 = 1;
pub const REFUSED_COUNT: u8 = 2;
pub const REFUSED_DIGEST: u8 = 3;
pub const REFUSED_MISSING: u8 = 4;
pub const REFUSED_UNSIGNED: u8 = 5;
pub const REFUSED_SLOT: u8 = 6;
pub const REFUSED_ROOT: u8 = 7;
pub const REFUSED_SET: u8 = 8;
pub const REFUSED_EPOCH: u8 = 9;
pub const REFUSED_SIGNATURE: u8 = 10;
pub const FORMAT: u8 = 8;
/// The root is built into the development twin with the aggregate: the check
/// shows the table matches the manifests the kernel carries, not that a
/// release key vouched for them (docs/security/boot-aggregate.md).
pub const ROOT_DEV_EMBEDDED: u8 = 1;
/// A release kernel: the root built in, signed by both keys of the trust
/// anchor for this kernel's manifests and the anchor's epoch (signed.rs).
pub const ROOT_RELEASE_SIGNED: u8 = 2;

/// Conjectured bits of the NOX profile (stark-core nox_params): `queries *
/// log2(blowup) + grinding`, capped at the bits of the challenge field.
pub const fn conjectured_bits(queries: u32, log_blowup: u32, grind: u32, field_bits: u32) -> u16 {
    let bits = queries * log_blowup + grind;
    if bits > field_bits {
        field_bits as u16
    } else {
        bits as u16
    }
}

/// What the check measured beside its verdict.
#[derive(Clone, Copy, Default)]
pub struct Taken {
    pub measured: u16,
    pub bits: u16,
    pub measure_us: u32,
    pub verify_us: u32,
}

/// The record of a kernel whose root is built in (ROOT_DEV_EMBEDDED).
pub fn encode(verdict: Option<Verdict>, t: Taken) -> [u8; RECORD_LEN] {
    encode_root(verdict, t, ROOT_DEV_EMBEDDED)
}

/// The record, the root of a judged verdict named `root`.
pub fn encode_root(verdict: Option<Verdict>, t: Taken, root: u8) -> [u8; RECORD_LEN] {
    let mut r = [0u8; RECORD_LEN];
    r[0] = RECORD_VERSION;
    let (state, refusal, index) = match verdict {
        None => (NOT_YET, 0, 0),
        Some(Verdict::Unproven) => (UNPROVEN, 0, 0),
        Some(Verdict::Passed { .. }) => (PASSED, 0, 0),
        Some(Verdict::Refused(Refusal::Proof)) => (REFUSED, REFUSED_PROOF, 0),
        Some(Verdict::Refused(Refusal::Count)) => (REFUSED, REFUSED_COUNT, 0),
        Some(Verdict::Refused(Refusal::Digest(i))) => (REFUSED, REFUSED_DIGEST, i),
        Some(Verdict::Refused(Refusal::Missing)) => (REFUSED, REFUSED_MISSING, 0),
        Some(Verdict::Refused(Refusal::Release(why))) => (REFUSED, released(why), 0),
    };
    r[1] = state;
    r[2] = refusal;
    r[3] = FORMAT;
    r[4..6].copy_from_slice(&t.bits.to_le_bytes());
    r[6..8].copy_from_slice(&t.measured.to_le_bytes());
    r[8..10].copy_from_slice(&index.to_le_bytes());
    r[10] = if verdict.is_some_and(|v| v != Verdict::Unproven) { root } else { 0 };
    r[12..16].copy_from_slice(&t.measure_us.to_le_bytes());
    r[16..20].copy_from_slice(&t.verify_us.to_le_bytes());
    r
}

/// The refusal code of a release root.
pub const fn released(why: SignedRefusal) -> u8 {
    match why {
        SignedRefusal::Unsigned => REFUSED_UNSIGNED,
        SignedRefusal::Malformed => REFUSED_SLOT,
        SignedRefusal::Root => REFUSED_ROOT,
        SignedRefusal::Set => REFUSED_SET,
        SignedRefusal::Epoch => REFUSED_EPOCH,
        SignedRefusal::Signature => REFUSED_SIGNATURE,
    }
}
