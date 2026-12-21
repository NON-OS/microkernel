// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the kernel holds for a bundle, and the two checks it makes with
//! it: the chunk hashes against the root, then each chunk against its
//! hash. Every size comes from the record, never from the disk.

use core::ops::Range;

use crate::error::BundleError;
use crate::header::{align, table_len};
use crate::index::Index;
use crate::layout::{BODY_AT, CHUNK, HASH_LEN, MAGIC};
use crate::name::Name;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    pub name: Name,
    pub root: [u8; 32],
    pub body_len: u64,
    pub table_len: u64,
}

impl Record {
    /// The record of the bundle file `file`, its table parsed and every
    /// chunk checked: what the build bakes into the kernel.
    ///
    /// # Errors
    ///
    /// The refusal of the table; `Chunks` for a file that is not its body
    /// and hashes exactly; `Chunk` for a chunk that does not match.
    pub fn of(file: &[u8]) -> Result<Record, BundleError> {
        let table = u64::try_from(table_len(file)?).map_err(|_| BundleError::Short)?;
        let body = file.get(BODY_AT..BODY_AT + 8).and_then(|b| b.try_into().ok());
        let body_len = body.map(u64::from_le_bytes).ok_or(BundleError::Short)?;
        let index = Index::parse(file, body_len)?;
        let partial = Record { name: *index.name(), root: [0; 32], body_len, table_len: table };
        let at = usize::try_from(partial.hashes_at()?).map_err(|_| BundleError::Short)?;
        let hashes = file.get(at..).ok_or(BundleError::Short)?;
        if u64::try_from(hashes.len()).ok() != Some(partial.chunk_count() * HASH_LEN as u64) {
            return Err(BundleError::Chunks(partial.chunk_count()));
        }
        let record = Record { root: *partial.root_hash(hashes).as_bytes(), ..partial };
        for i in 0..record.chunk_count() {
            let span = record.chunk_span(i).ok_or(BundleError::Chunk(i))?;
            let bytes = usize::try_from(span.start).ok().zip(usize::try_from(span.end).ok());
            let bytes = bytes.and_then(|(a, b)| file.get(a..b)).ok_or(BundleError::Chunk(i))?;
            record.check_chunk(hashes, i, bytes)?;
        }
        Ok(record)
    }

    #[must_use]
    pub fn chunk_count(&self) -> u64 {
        self.body_len.div_ceil(CHUNK)
    }

    /// Where the chunk hashes start: the body rounded to the boundary.
    ///
    /// # Errors
    ///
    /// `BodyLength` when the rounding passes u64.
    pub fn hashes_at(&self) -> Result<u64, BundleError> {
        align(self.body_len).ok_or(BundleError::BodyLength(self.body_len))
    }

    /// Whether `hashes` are the chunk hashes the root was made over.
    ///
    /// # Errors
    ///
    /// `Root` when they are not; their count is in the root.
    pub fn check_hashes(&self, hashes: &[u8]) -> Result<(), BundleError> {
        if blake3::Hash::from(self.root) == self.root_hash(hashes) {
            Ok(())
        } else {
            Err(BundleError::Root)
        }
    }

    #[must_use]
    /// The bytes of the body chunk `i` covers, None past the last.
    pub fn chunk_span(&self, i: u64) -> Option<Range<u64>> {
        let start = i.checked_mul(CHUNK).filter(|&s| s < self.body_len)?;
        Some(start..start.checked_add(CHUNK).map_or(self.body_len, |e| e.min(self.body_len)))
    }

    #[must_use]
    /// The chunks a read of `len` bytes at `offset` touches, None when the
    /// read leaves the body.
    pub fn chunks_touched(&self, offset: u64, len: u64) -> Option<Range<u64>> {
        let end = offset.checked_add(len).filter(|&e| e <= self.body_len)?;
        Some(offset / CHUNK..end.div_ceil(CHUNK))
    }

    /// Whether `bytes` are chunk `i` of the body, against `hashes`
    /// already checked by `check_hashes`.
    ///
    /// # Errors
    ///
    /// `Chunk(i)` when they are not, or `i` has no hash.
    pub fn check_chunk(&self, hashes: &[u8], i: u64, bytes: &[u8]) -> Result<(), BundleError> {
        let at = usize::try_from(i).ok().and_then(|i| i.checked_mul(HASH_LEN));
        let held = at.and_then(|a| hashes.get(a..a.checked_add(HASH_LEN)?));
        let held = held.and_then(|h| <[u8; 32]>::try_from(h).ok());
        match held {
            Some(h) if blake3::Hash::from(h) == blake3::hash(bytes) => Ok(()),
            _ => Err(BundleError::Chunk(i)),
        }
    }

    fn root_hash(&self, hashes: &[u8]) -> blake3::Hash {
        let mut h = blake3::Hasher::new();
        h.update(&MAGIC);
        h.update(self.name.field());
        h.update(&self.body_len.to_le_bytes());
        h.update(&self.table_len.to_le_bytes());
        h.update(hashes);
        h.finalize()
    }
}
