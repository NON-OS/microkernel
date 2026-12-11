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

//! A blob PCR 14 record, shaped as src/security/capsule_measure/event.rs
//! shapes those of a capsule: an event body, whose SHA-256 is what the TPM
//! extends. The body binds the digest of the blob to the name it was loaded as.

use super::error::FirmwareRefusal;
use super::manifest::{Manifest, NAME_MAX};

/// The PCR capsules are measured into (PCR_CAPSULE in capsule_measure).
pub const PCR_FIRMWARE: u32 = 14;

/// The event type, next to EV_NONOS_CAPSULE (0x4E4F_4E01) in that PCR.
pub const EV_NONOS_FIRMWARE: u32 = 0x4E4F_4E02;

const BODY_MAX: usize = 32 + 1 + NAME_MAX;

/// One measured blob, ready to extend and log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    pub pcr: u32,
    pub event: u32,
    /// The SHA-256 of the blob.
    pub blob: [u8; 32],
    body: [u8; BODY_MAX],
    len: usize,
}

impl Record {
    /// The event body: the digest of the blob, the length of the name, the name.
    pub fn body(&self) -> &[u8] {
        &self.body[..self.len]
    }

    /// What the TPM extends PCR 14 with.
    pub fn digest(&self) -> [u8; 32] {
        nonos_hash::sha256(self.body())
    }

    /// The SHA-256 bank of PCR 14 after this record, from its value before.
    pub fn extend(&self, pcr: &[u8; 32]) -> [u8; 32] {
        let mut input = [0u8; 64];
        input[..32].copy_from_slice(pcr);
        input[32..].copy_from_slice(&self.digest());
        nonos_hash::sha256(&input)
    }
}

/// Hashes `blob` and returns its record, if the manifest lists it under
/// `name` with that digest. Called before the blob is copied to the card.
pub fn measure(manifest: &Manifest, name: &[u8], blob: &[u8]) -> Result<Record, FirmwareRefusal> {
    if blob.is_empty() {
        return Err(FirmwareRefusal::EmptyBlob);
    }
    let entry = manifest.find(name).ok_or(FirmwareRefusal::NotOnManifest)?;
    let got = nonos_hash::sha256(blob);
    if got != entry.digest {
        return Err(FirmwareRefusal::DigestMismatch { want: entry.digest, got });
    }
    let name = entry.name();
    let mut body = [0u8; BODY_MAX];
    body[..32].copy_from_slice(&got);
    body[32] = name.len() as u8;
    body[33..33 + name.len()].copy_from_slice(name);
    Ok(Record { pcr: PCR_FIRMWARE, event: EV_NONOS_FIRMWARE, blob: got, body, len: 33 + name.len() })
}
