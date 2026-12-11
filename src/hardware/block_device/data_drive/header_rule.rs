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

//! What the kernel takes from the header of a data drive before it keeps the
//! drive (userland/nonos_pkg_drive layout.rs): its shape, here, and its
//! two signatures over bytes 0..256, against the keys of the trust anchor that
//! sign capsules (verify.rs). The header the kernel keeps is the one it
//! checked: reads of its sectors are answered from that copy (`overlay`),
//! so the tree roots a reader checks every chunk against are the verified
//! ones, whatever the device returns later. Pure, so kernel_proofs holds it.

use super::rule::role_of;

pub(crate) const HEADER_BYTES: usize = 4096;
pub(crate) const SIGNED_BYTES: usize = 256;
const VERSION: u32 = 1;
const VERSION_AT: usize = 8;
const DOMAIN: &[u8; 16] = b"nonos.pkg-drive\0";
const DOMAIN_AT: usize = 184;
const SERIAL_AT: usize = 200;
pub(crate) const ED25519_AT: usize = 256;
pub(crate) const ED25519_BYTES: usize = 64;
pub(crate) const MLDSA65_AT: usize = ED25519_AT + ED25519_BYTES;
pub(crate) const MLDSA65_BYTES: usize = 3309;

/// Why a header is not one the kernel keeps a drive for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// No package drive magic, or a role that is neither 1 nor 2.
    NotADrive,
    Version,
    /// The signed part is not that of a package drive header.
    Domain,
    /// Older than the floor held for its role.
    Rollback,
    Signature,
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn u64_at(b: &[u8], at: usize) -> u64 {
    let mut w = [0u8; 8];
    w.copy_from_slice(&b[at..at + 8]);
    u64::from_le_bytes(w)
}

/// The role and serial of `block`, if its shape is a drive and its
/// serial is at least `floor`. The signatures are checked apart.
pub(crate) fn shape(block: &[u8; HEADER_BYTES], floor: u64) -> Result<(u8, u64), Refused> {
    let role = role_of(block).ok_or(Refused::NotADrive)?;
    if u32_at(block, VERSION_AT) != VERSION {
        return Err(Refused::Version);
    }
    if &block[DOMAIN_AT..DOMAIN_AT + 16] != DOMAIN {
        return Err(Refused::Domain);
    }
    let serial = u64_at(block, SERIAL_AT);
    if serial < floor {
        return Err(Refused::Rollback);
    }
    Ok((role, serial))
}

/// Sectors `lba`.. of a read, `out`, with every byte the header covers
/// (its first HEADER_BYTES) taken from the kept, verified `header`.
pub(crate) fn overlay(lba: u64, out: &mut [u8], header: &[u8; HEADER_BYTES]) {
    let start = lba.saturating_mul(512);
    if start >= HEADER_BYTES as u64 {
        return;
    }
    let from = start as usize;
    let n = (HEADER_BYTES - from).min(out.len());
    out[..n].copy_from_slice(&header[from..from + n]);
}
