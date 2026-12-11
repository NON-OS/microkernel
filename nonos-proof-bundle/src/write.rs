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

//! The writer: refuses what the parser refuses, so every bundle it writes
//! parses back to the same entries.

use crate::frame::order;
use crate::{
    Entry, Refusal, DIGEST_BYTES, ENTRY_HEAD, FLAGS_AT, HEAD, MAGIC, MAX_BYTES, MAX_ENTRIES,
    NONCE_AT, VERSION, VERSION_AT,
};
use sha2::{Digest, Sha256};

/// The bytes `entries` take as a bundle, digest included, or why they cannot
/// be one.
pub fn encoded_len(entries: &[Entry<'_>]) -> Result<usize, Refusal> {
    if entries.is_empty() || entries.len() > MAX_ENTRIES {
        return Err(Refusal::Count);
    }
    order(entries.iter().map(|e| e.kind))?;
    let mut total = HEAD + DIGEST_BYTES;
    for e in entries {
        if e.bytes.is_empty() || u32::try_from(e.bytes.len()).is_err() {
            return Err(Refusal::Length);
        }
        total = total.saturating_add(ENTRY_HEAD + e.bytes.len());
    }
    if total > MAX_BYTES {
        return Err(Refusal::Size);
    }
    Ok(total)
}

/// Write the bundle of `entries` answering `nonce` into `out`; the number of
/// bytes written.
pub fn write(nonce: &[u8; 32], entries: &[Entry<'_>], out: &mut [u8]) -> Result<usize, Refusal> {
    let total = encoded_len(entries)?;
    let out = out.get_mut(..total).ok_or(Refusal::Space)?;
    out[..VERSION_AT].copy_from_slice(MAGIC);
    out[VERSION_AT..FLAGS_AT].copy_from_slice(&VERSION.to_le_bytes());
    out[FLAGS_AT..NONCE_AT].copy_from_slice(&0u16.to_le_bytes());
    out[NONCE_AT..HEAD - 2].copy_from_slice(nonce);
    out[HEAD - 2..HEAD].copy_from_slice(&(entries.len() as u16).to_le_bytes());
    let mut at = HEAD;
    for e in entries {
        out[at..at + 2].copy_from_slice(&e.kind.code().to_le_bytes());
        out[at + 2..at + 6].copy_from_slice(&(e.bytes.len() as u32).to_le_bytes());
        at += ENTRY_HEAD;
        out[at..at + e.bytes.len()].copy_from_slice(e.bytes);
        at += e.bytes.len();
    }
    let digest = Sha256::digest(&out[..at]);
    out[at..at + DIGEST_BYTES].copy_from_slice(&digest);
    Ok(total)
}
