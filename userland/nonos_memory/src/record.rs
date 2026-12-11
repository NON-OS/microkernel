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
//! A sealed record: header, nonce, ciphertext and tag.
//!
//! The header is the associated data, so a record moved to another label or
//! id, or a header edited to name one, fails its tag under every key.

use nonos_seal::{NONCE_LEN, TAG_LEN};

use crate::error::MemoryError;
use crate::keys::KeyTable;
use crate::label::{Label, RecordId};

const MAGIC: &[u8; 8] = b"NONOSMEM";
const VERSION: u8 = 1;

/// Magic, version, three reserved zero bytes, label and record id.
pub const HEADER_LEN: usize = 8 + 1 + 3 + 8 + 8;

/// The bytes a sealed record adds to its plaintext.
pub const OVERHEAD: usize = HEADER_LEN + NONCE_LEN + TAG_LEN;

/// What a sealed record says it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub label: Label,
    pub record: RecordId,
}

impl Header {
    pub fn bytes(&self) -> [u8; HEADER_LEN] {
        let mut h = [0u8; HEADER_LEN];
        h[..8].copy_from_slice(MAGIC);
        h[8] = VERSION;
        h[12..20].copy_from_slice(&self.label.0.to_le_bytes());
        h[20..28].copy_from_slice(&self.record.0.to_le_bytes());
        h
    }

    /// The header of a blob, checked before any key is looked up.
    pub fn parse(blob: &[u8]) -> Result<Self, MemoryError> {
        if blob.len() < OVERHEAD {
            return Err(MemoryError::BadLength);
        }
        if &blob[..8] != MAGIC || blob[8] != VERSION || blob[9..12] != [0; 3] {
            return Err(MemoryError::BadHeader);
        }
        let word = |at: usize| u64::from_le_bytes(blob[at..at + 8].try_into().unwrap_or([0; 8]));
        Ok(Header { label: Label(word(12)), record: RecordId(word(20)) })
    }
}

/// Seals `plaintext` as `record` of `label` into `out`; the bytes written.
pub fn seal(
    keys: &KeyTable,
    head: Header,
    nonce: &[u8; NONCE_LEN],
    plaintext: &[u8],
    out: &mut [u8],
) -> Result<usize, MemoryError> {
    if nonce.iter().all(|&b| b == 0) {
        return Err(MemoryError::NoEntropy);
    }
    let key = keys.key(head.label, head.record).ok_or(MemoryError::NoKey)?;
    if out.len() < plaintext.len() + OVERHEAD {
        return Err(MemoryError::BadLength);
    }
    let aad = head.bytes();
    out[..HEADER_LEN].copy_from_slice(&aad);
    out[HEADER_LEN..HEADER_LEN + NONCE_LEN].copy_from_slice(nonce);
    let body = &mut out[HEADER_LEN + NONCE_LEN..];
    Ok(HEADER_LEN + NONCE_LEN + nonos_seal::seal(key, nonce, &aad, plaintext, body)?)
}

/// Opens a sealed record into `out`: its header and the plaintext length.
/// A record whose key was forgotten is `NoKey`.
pub fn open(keys: &KeyTable, blob: &[u8], out: &mut [u8]) -> Result<(Header, usize), MemoryError> {
    let head = Header::parse(blob)?;
    let key = keys.key(head.label, head.record).ok_or(MemoryError::NoKey)?;
    let nonce: [u8; NONCE_LEN] =
        blob[HEADER_LEN..HEADER_LEN + NONCE_LEN].try_into().map_err(|_| MemoryError::BadLength)?;
    let n =
        nonos_seal::open(key, &nonce, &blob[..HEADER_LEN], &blob[HEADER_LEN + NONCE_LEN..], out)?;
    Ok((head, n))
}
