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
//! The key table as bytes, for sealing to the machine.
//!
//! Magic, version, three reserved zero bytes, the record count and the
//! generation, then for each record its label, its id and its key, in label
//! and then record order. One table has one encoding: `decode` refuses records out of
//! order, repeated, or with an all-zero key.

use alloc::vec::Vec;

use crate::error::MemoryError;
use crate::keys::KeyTable;
use crate::label::{Label, RecordId};

const MAGIC: &[u8; 8] = b"NONOSMKT";
const VERSION: u8 = 2;
const HEAD: usize = 24;
const ENTRY: usize = 48;

pub(crate) fn encode(keys: &KeyTable, generation: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEAD + ENTRY * keys.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&[VERSION, 0, 0, 0]);
    out.extend_from_slice(&(keys.len() as u32).to_le_bytes());
    out.extend_from_slice(&generation.to_le_bytes());
    for (label, record, key) in keys.entries() {
        out.extend_from_slice(&label.0.to_le_bytes());
        out.extend_from_slice(&record.0.to_le_bytes());
        out.extend_from_slice(key);
    }
    out
}

pub(crate) fn decode(bytes: &[u8]) -> Result<(KeyTable, u64), MemoryError> {
    if bytes.len() < HEAD || &bytes[..8] != MAGIC || bytes[8..12] != [VERSION, 0, 0, 0] {
        return Err(MemoryError::BadTable);
    }
    let count = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
    let generation = u64::from_le_bytes(bytes[16..24].try_into().unwrap_or([0; 8]));
    let body = &bytes[HEAD..];
    if count.checked_mul(ENTRY) != Some(body.len()) {
        return Err(MemoryError::BadTable);
    }
    let mut keys = KeyTable::new();
    let mut last: Option<(Label, RecordId)> = None;
    for entry in body.chunks_exact(ENTRY) {
        let word = |at: usize| u64::from_le_bytes(entry[at..at + 8].try_into().unwrap_or([0; 8]));
        let at = (Label(word(0)), RecordId(word(8)));
        if last.is_some_and(|l| l >= at) {
            return Err(MemoryError::BadTable);
        }
        let key: [u8; 32] = entry[16..].try_into().map_err(|_| MemoryError::BadTable)?;
        keys.insert(at.0, at.1, key).map_err(|_| MemoryError::BadTable)?;
        last = Some(at);
    }
    Ok((keys, generation))
}
