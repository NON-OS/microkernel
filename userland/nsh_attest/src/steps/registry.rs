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

//! Step 7: the registry. The entries fold to the root the quote bound and
//! give the release set it bound, and
//! the count the document states is the count sent. The kernel quotes only
//! when its registry is complete, checked before and after the quote; the
//! unbound flag that says so is only held to the 1 it always writes, never
//! taken as the evidence. A release host runs vendor-root capsules only,
//! for the whole boot, as step 5 holds PCR 14 to: every entry authority
//! is that of the vendor, Network or not. Every capsule holding Network is the
//! those of release: its `nsh.front`, exactly once, or one of its network stack.

use super::format::{DOMAIN, ENTRY_LEN};
use crate::{Doc, Refusal, Release};
use alloc::vec::Vec;

/// `Capability::Network` in the mask of the entry (src/capabilities/types).
pub const NETWORK: u64 = 1 << 2;
/// The authority byte of a capsule the root of the vendor admitted.
pub const VENDOR: u8 = 0;

fn network(e: &[u8]) -> bool {
    let caps = u64::from_be_bytes([e[36], e[37], e[38], e[39], e[40], e[41], e[42], e[43]]);
    caps & NETWORK != 0
}

/// The root the kernel folds these entries to: the domain, the count from
/// the byte length, then the entries.
pub fn fold(entries: &[u8]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(DOMAIN);
    h.update(&((entries.len() / ENTRY_LEN) as u32).to_be_bytes());
    h.update(entries);
    *h.finalize().as_bytes()
}

/// The release set of these entries, as the kernel takes it: every
/// measurement but the firmware entry (pid 0).
pub fn set_of(entries: &[u8]) -> [u8; 32] {
    let mut m: Vec<[u8; 32]> = entries
        .chunks_exact(ENTRY_LEN)
        .filter(|e| e[..4] != [0; 4])
        .map(|e| e[4..36].try_into().unwrap_or([0; 32]))
        .collect();
    super::release_set::release_set(&mut m)
}

pub fn registry(doc: &Doc<'_>, entries: &[u8], release: &Release) -> Result<(), Refusal> {
    // Whole records, 1 to 1024: `Evidence::verify` read them with nsh_wire.
    let n = entries.len() / ENTRY_LEN;
    if fold(entries) != *doc.registry_root || set_of(entries) != *doc.release_set {
        return Err(Refusal::Registry);
    }
    if !doc.registry_complete {
        return Err(Refusal::RegistryIncomplete);
    }
    if doc.capsule_count as usize != n {
        return Err(Refusal::CapsuleCount);
    }
    if entries.chunks_exact(ENTRY_LEN).any(|e| e[44] != VENDOR) {
        return Err(Refusal::NotVendor);
    }
    let net: Vec<&[u8]> = entries.chunks_exact(ENTRY_LEN).filter(|e| network(e)).collect();
    let listed =
        |e: &&[u8]| e[4..36] == release.front || release.network.iter().any(|m| e[4..36] == *m);
    if !net.iter().all(listed) {
        return Err(Refusal::NetworkCapsule);
    }
    match net.iter().filter(|e| e[4..36] == release.front).count() {
        1 => Ok(()),
        _ => Err(Refusal::Front),
    }
}
