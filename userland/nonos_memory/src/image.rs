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

//! The store as bytes for a disk, and back. The image holds the sealed
//! records alone: no key, and no word, since the index is made again from
//! the texts as they open. A record opens only under the key table, sealed
//! to the machine on its own with its generation (`sealed.rs`), so an image
//! kept from before a forget gives back nothing of what was forgotten.
//!
//! Magic, version, three reserved zero bytes, the next record id and the
//! record count, then each sealed record as its length and its bytes, in
//! label and then record order. A record is kept once the table holding its
//! key is written after the image holding it, and forgotten once the table
//! without its key is written before the image without it. So a record of
//! the image with no key in the table was never kept or was forgotten, and
//! is left out; a key of the table with no record in the image, or with an
//! id at or past the next one, means a record taken out of the image or an
//! image older than the table, and is refused. A raised next id only skips
//! ids.

use alloc::vec;
use alloc::vec::Vec;

use crate::error::MemoryError;
use crate::keys::KeyTable;
use crate::label::{Label, RecordId};
use crate::record::{open, Header};
use crate::store::Store;
use crate::wipe::wipe;

const MAGIC: &[u8; 8] = b"NONOSMST";
const VERSION: u8 = 1;
const HEAD: usize = 24;

impl Store {
    /// The sealed records of the store as one image; an amnesic store,
    /// whose records must never reach a disk, is refused.
    pub fn image(&self) -> Result<Vec<u8>, MemoryError> {
        if self.keys.is_amnesic() {
            return Err(MemoryError::Amnesic);
        }
        let blobs = self.parts.values().flat_map(|p| p.blobs.values());
        let mut out = Vec::from(&MAGIC[..]);
        out.extend_from_slice(&[VERSION, 0, 0, 0]);
        out.extend_from_slice(&self.next.to_le_bytes());
        out.extend_from_slice(&(blobs.clone().count() as u32).to_le_bytes());
        for blob in blobs {
            out.extend_from_slice(&(blob.len() as u32).to_le_bytes());
            out.extend_from_slice(blob);
        }
        Ok(out)
    }

    /// The store `image` holds, its records opened under `keys` and their
    /// words indexed again. `BadImage` for bytes not in the format, records
    /// out of order or past the next id, or a key with no record;
    /// `AuthFailed` for a record changed.
    pub fn load(keys: KeyTable, image: &[u8]) -> Result<Store, MemoryError> {
        if keys.is_amnesic() {
            return Err(MemoryError::Amnesic);
        }
        if image.len() < HEAD || &image[..8] != MAGIC || image[8..12] != [VERSION, 0, 0, 0] {
            return Err(MemoryError::BadImage);
        }
        let next = u64::from_le_bytes(image[12..20].try_into().unwrap_or([0; 8]));
        let count = u32::from_le_bytes(image[20..24].try_into().unwrap_or([0; 4]));
        let (mut store, mut at, mut last) = (Store::new(), HEAD, None);
        for _ in 0..count {
            let len = image.get(at..at + 4).ok_or(MemoryError::BadImage)?;
            let len = u32::from_le_bytes([len[0], len[1], len[2], len[3]]) as usize;
            let blob = image[at + 4..].get(..len).ok_or(MemoryError::BadImage)?;
            at += 4 + len;
            let Header { label, record } = Header::parse(blob)?;
            if record.0 >= next || last.is_some_and(|l: (Label, RecordId)| l >= (label, record)) {
                return Err(MemoryError::BadImage);
            }
            last = Some((label, record));
            let mut text = vec![0u8; blob.len()];
            let opened = open(&keys, blob, &mut text);
            if let Ok((_, n)) = opened {
                store.parts.entry(label).or_default().add(record, &text[..n], blob.to_vec());
            }
            wipe(&mut text);
            match opened {
                Ok(_) | Err(MemoryError::NoKey) => {}
                Err(e) => return Err(e),
            }
        }
        if at != image.len() {
            return Err(MemoryError::BadImage);
        }
        let kept =
            |l: &Label, r: &RecordId| store.parts.get(l).is_some_and(|p| p.blobs.contains_key(r));
        if !keys.entries().all(|(l, r, _)| kept(&l, &r)) {
            return Err(MemoryError::BadImage);
        }
        (store.keys, store.next) = (keys, next);
        Ok(store)
    }
}
