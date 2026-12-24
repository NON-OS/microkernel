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

//! The release root of the boot aggregate, pure, with no imports, for the
//! kernel (release.rs) and the tool that makes it (nonos-stark-enroll
//! aggregate-root) to share one layout.
//!
//! The record the release key signs, 136 bytes:
//!
//! ```text
//! 0..32     DOMAIN
//! 32..40    epoch, u64 little-endian: the epoch of the trust anchor policy
//! 40..72    kernel: BLAKE3 of the kernel ELF as built, its slot unsigned
//! 72..104   program set: BLAKE3 of SET_DOMAIN, the count of manifests as a
//!           u32 little-endian, and the measurement of each, in order
//! 104..136  root: the aggregate root built into the kernel
//! ```
//!
//! The kernel carries a slot of SLOT_LEN bytes in its read-only data. As built
//! it opens with UNSIGNED and is zero after; `aggregate-root install` writes
//! SIGNED, the record, the Ed25519 signature and the ML-DSA-65 signature over
//! the record into it, in the ELF file, before the loader's signature is made
//! over that file. The kernel judges the record against the root and the
//! manifests it carries and the epoch of its trust anchor, then both
//! signatures against the anchor's keys. The kernel field is checked where the
//! ELF is at hand, by install; the loader's kernel slot then covers the bytes
//! install wrote.

pub const DOMAIN: [u8; 32] = *b"NONOS boot aggregate root v1\0\0\0\0";
pub const SET_DOMAIN: &[u8] = b"NONOS boot aggregate set v1";
pub const RECORD_LEN: usize = 136;
pub const ED25519_SIG_LEN: usize = 64;
pub const MLDSA65_SIG_LEN: usize = 3309;
pub const MARK_LEN: usize = 16;
pub const UNSIGNED: [u8; MARK_LEN] = *b"NONOS-AGG-UNSIGN";
pub const SIGNED: [u8; MARK_LEN] = *b"NONOS-AGG-SIGNED";
pub const SLOT_LEN: usize = MARK_LEN + RECORD_LEN + ED25519_SIG_LEN + MLDSA65_SIG_LEN;

/// The slot as the kernel is built with it.
pub const fn unsigned_slot() -> [u8; SLOT_LEN] {
    let mut s = [0u8; SLOT_LEN];
    let mut i = 0;
    while i < MARK_LEN {
        s[i] = UNSIGNED[i];
        i += 1;
    }
    s
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    pub epoch: u64,
    pub kernel: [u8; 32],
    pub set: [u8; 32],
    pub root: [u8; 32],
}

/// Why a release kernel refuses the signed root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignedRefusal {
    /// The slot is as built: no signature was installed.
    Unsigned,
    /// The slot is neither as built nor signed, or the record is not one.
    Malformed,
    /// The record signs another aggregate root than the one built in.
    Root,
    /// The record signs another set of capsule manifests.
    Set,
    /// The record is for another epoch of the trust anchor.
    Epoch,
    /// A signature is not by a key of the trust anchor.
    Signature,
}

pub fn encode(r: &Record) -> [u8; RECORD_LEN] {
    let mut b = [0u8; RECORD_LEN];
    b[..32].copy_from_slice(&DOMAIN);
    b[32..40].copy_from_slice(&r.epoch.to_le_bytes());
    b[40..72].copy_from_slice(&r.kernel);
    b[72..104].copy_from_slice(&r.set);
    b[104..136].copy_from_slice(&r.root);
    b
}

/// The record in `b`, or None when it does not open with DOMAIN.
pub fn decode(b: &[u8; RECORD_LEN]) -> Option<Record> {
    if b[..32] != DOMAIN {
        return None;
    }
    let mut epoch = [0u8; 8];
    epoch.copy_from_slice(&b[32..40]);
    let field = |at: usize| {
        let mut f = [0u8; 32];
        f.copy_from_slice(&b[at..at + 32]);
        f
    };
    Some(Record {
        epoch: u64::from_le_bytes(epoch),
        kernel: field(40),
        set: field(72),
        root: field(104),
    })
}

/// Feed the bytes the program set is the BLAKE3 of, in order.
pub fn set_input(measured: &[[u8; 32]], feed: &mut dyn FnMut(&[u8])) {
    feed(SET_DOMAIN);
    feed(&(measured.len() as u32).to_le_bytes());
    for m in measured {
        feed(m);
    }
}

/// The parts of a signed slot.
pub struct Signed<'a> {
    pub record: &'a [u8; RECORD_LEN],
    pub ed25519: &'a [u8],
    pub mldsa65: &'a [u8],
}

/// A slot as built is Unsigned; one that is not signed either is Malformed.
pub fn split(slot: &[u8; SLOT_LEN]) -> Result<Signed<'_>, SignedRefusal> {
    if slot[..MARK_LEN] == UNSIGNED {
        return Err(SignedRefusal::Unsigned);
    }
    if slot[..MARK_LEN] != SIGNED {
        return Err(SignedRefusal::Malformed);
    }
    let (record, rest) = slot[MARK_LEN..].split_at(RECORD_LEN);
    let (ed25519, mldsa65) = rest.split_at(ED25519_SIG_LEN);
    let record = record.try_into().map_err(|_| SignedRefusal::Malformed)?;
    Ok(Signed { record, ed25519, mldsa65 })
}

/// The slot install writes.
pub fn join(record: &[u8; RECORD_LEN], ed25519: &[u8], mldsa65: &[u8]) -> Option<[u8; SLOT_LEN]> {
    if ed25519.len() != ED25519_SIG_LEN || mldsa65.len() != MLDSA65_SIG_LEN {
        return None;
    }
    let mut s = [0u8; SLOT_LEN];
    s[..MARK_LEN].copy_from_slice(&SIGNED);
    s[MARK_LEN..MARK_LEN + RECORD_LEN].copy_from_slice(record);
    s[MARK_LEN + RECORD_LEN..MARK_LEN + RECORD_LEN + ED25519_SIG_LEN].copy_from_slice(ed25519);
    s[MARK_LEN + RECORD_LEN + ED25519_SIG_LEN..].copy_from_slice(mldsa65);
    Some(s)
}

/// The record against what the kernel holds: its root, the program set of
/// the manifests it measured and the epoch of its trust anchor. The
/// signatures are judged after, by whoever holds the keys.
pub fn judge(
    record: &[u8; RECORD_LEN],
    root: &[u8; 32],
    set: &[u8; 32],
    epoch: u64,
) -> Result<Record, SignedRefusal> {
    let r = decode(record).ok_or(SignedRefusal::Malformed)?;
    if r.root != *root {
        return Err(SignedRefusal::Root);
    }
    if r.set != *set {
        return Err(SignedRefusal::Set);
    }
    if r.epoch != epoch {
        return Err(SignedRefusal::Epoch);
    }
    Ok(r)
}
