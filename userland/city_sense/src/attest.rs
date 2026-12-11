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
//! The attestation registry as `MkAttestEntries` writes it: 45 bytes per
//! running capsule, big-endian, `pid u32 | measurement [32] | caps u64 |
//! authority u8` (src/security/attest_registry/entry.rs).

use alloc::collections::BTreeMap;

pub const ENTRY_LEN: usize = 45;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attested {
    pub measurement: [u8; 32],
    pub caps: u64,
}

/// Each whole entry in `bytes`, by pid.
pub fn parse(bytes: &[u8]) -> BTreeMap<u32, Attested> {
    let mut out = BTreeMap::new();
    for e in bytes.chunks_exact(ENTRY_LEN) {
        let mut pid = [0u8; 4];
        pid.copy_from_slice(&e[..4]);
        let mut measurement = [0u8; 32];
        measurement.copy_from_slice(&e[4..36]);
        let mut caps = [0u8; 8];
        caps.copy_from_slice(&e[36..44]);
        out.insert(
            u32::from_be_bytes(pid),
            Attested { measurement, caps: u64::from_be_bytes(caps) },
        );
    }
    out
}
