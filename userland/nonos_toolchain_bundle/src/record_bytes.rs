// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A record as the kernel bakes it, 80 bytes, and the file of them the
//! build writes: name, root, body length and table length, sorted by name.

use alloc::vec::Vec;

use crate::error::BundleError;
use crate::layout::{CHUNK, ENTRY_LEN, HEADER_LEN, MAX_CHUNKS, NAME_LEN};
use crate::name::Name;
use crate::record::Record;

pub const RECORD_LEN: usize = 80;
/// Bundles a kernel holds records for, the most a region lists.
pub const MAX_BUNDLES: usize = 64;

impl Record {
    #[must_use]
    pub fn to_bytes(&self) -> [u8; RECORD_LEN] {
        let mut out = [0u8; RECORD_LEN];
        out[..NAME_LEN].copy_from_slice(self.name.field());
        out[32..64].copy_from_slice(&self.root);
        out[64..72].copy_from_slice(&self.body_len.to_le_bytes());
        out[72..80].copy_from_slice(&self.table_len.to_le_bytes());
        out
    }

    /// The record in `raw`, its sizes held to what a bundle can have.
    ///
    /// # Errors
    ///
    /// `Name`, `TableLength` or `BodyLength` for the field that breaks.
    pub fn from_bytes(raw: &[u8; RECORD_LEN]) -> Result<Record, BundleError> {
        let long = |at: usize| {
            let mut b = [0u8; 8];
            b.copy_from_slice(&raw[at..at + 8]);
            u64::from_le_bytes(b)
        };
        let name = Name::from_field(&raw[..NAME_LEN])?;
        let mut root = [0u8; 32];
        root.copy_from_slice(&raw[32..64]);
        let (body_len, table_len) = (long(64), long(72));
        let entries = table_len.checked_sub(HEADER_LEN as u64);
        if entries.is_none_or(|n| n % ENTRY_LEN as u64 != 0) {
            return Err(BundleError::TableLength(table_len));
        }
        if body_len < table_len || body_len.div_ceil(CHUNK) > MAX_CHUNKS {
            return Err(BundleError::BodyLength(body_len));
        }
        Ok(Record { name, root, body_len, table_len })
    }
}

/// The records file of `records`, sorted by name.
///
/// # Errors
///
/// `Count` past `MAX_BUNDLES`, `Name` for two records of one name.
pub fn records_file(records: &[Record]) -> Result<Vec<u8>, BundleError> {
    let mut sorted: Vec<&Record> = records.iter().collect();
    sorted.sort_by(|a, b| a.name.as_str().cmp(b.name.as_str()));
    if sorted.len() > MAX_BUNDLES {
        return Err(BundleError::Count(u32::try_from(sorted.len()).unwrap_or(u32::MAX)));
    }
    if sorted.windows(2).any(|w| w[0].name == w[1].name) {
        return Err(BundleError::Name);
    }
    Ok(sorted.iter().flat_map(|r| r.to_bytes()).collect())
}

/// The records in a records file, which must be whole and sorted.
///
/// # Errors
///
/// `Short` for a length that is not whole records, `Count` past
/// `MAX_BUNDLES`, `Order` for names out of order or repeated, or the
/// refusal of a record.
pub fn parse_records(file: &[u8]) -> Result<Vec<Record>, BundleError> {
    if !file.len().is_multiple_of(RECORD_LEN) {
        return Err(BundleError::Short);
    }
    if file.len() / RECORD_LEN > MAX_BUNDLES {
        return Err(BundleError::Count(u32::try_from(file.len() / RECORD_LEN).unwrap_or(u32::MAX)));
    }
    let mut records: Vec<Record> = Vec::with_capacity(file.len() / RECORD_LEN);
    for (i, raw) in file.chunks_exact(RECORD_LEN).enumerate() {
        let raw: &[u8; RECORD_LEN] = raw.try_into().map_err(|_| BundleError::Short)?;
        let record = Record::from_bytes(raw)?;
        if records.last().is_some_and(|r| r.name.as_str() >= record.name.as_str()) {
            return Err(BundleError::Order(u32::try_from(i).unwrap_or(u32::MAX)));
        }
        records.push(record);
    }
    Ok(records)
}
