// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The list at the start of `NONOS-TOOLS`. It says only where each bundle
//! starts; each length comes from the record the kernel baked for the
//! name, so a hostile list can move a bundle but never size one.
//!
//! ```text
//!   0..8 "NONOSTL1", 8..12 version 1, 12..16 bundle count, then 48 bytes
//!   a bundle from 16: name 0..32, start 32..40, 40..48 zero; zero to 4096
//! ```

use alloc::vec::Vec;

use crate::layout::{ALIGN, HASH_LEN};
use crate::name::Name;
use crate::record::Record;
use crate::record_bytes::MAX_BUNDLES;
use crate::region_error::RegionError;

pub const LIST_LEN: usize = 4096;
pub const LIST_MAGIC: [u8; 8] = *b"NONOSTL1";
pub const LIST_VERSION: u32 = 1;
pub(crate) const SLOT_AT: usize = 16;
pub(crate) const SLOT_LEN: usize = 48;

/// A bundle the list places, with the record that sizes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    pub record: Record,
    /// Bytes from the start of the partition.
    pub start: u64,
}

/// Bytes a bundle takes in the region: its body, rounded to the boundary,
/// and its chunk hashes. None past u64.
#[must_use]
pub fn bundle_len(record: &Record) -> Option<u64> {
    let hashes = record.chunk_count().checked_mul(HASH_LEN as u64)?;
    record.hashes_at().ok()?.checked_add(hashes)
}

/// The bundles `list` places in a partition `partition_len` bytes long,
/// each sized by its record among `records`, sorted by start.
///
/// # Errors
///
/// The first rule the list breaks; the whole list is refused.
pub fn parse_list(
    list: &[u8],
    partition_len: u64,
    records: &[Record],
) -> Result<Vec<Placed>, RegionError> {
    let list = list.get(..LIST_LEN).ok_or(RegionError::Short)?;
    if partition_len < LIST_LEN as u64 {
        return Err(RegionError::Short);
    }
    let word = |at: usize| u32::from_le_bytes([list[at], list[at + 1], list[at + 2], list[at + 3]]);
    if list[..8] != LIST_MAGIC {
        return Err(RegionError::Magic);
    }
    if word(8) != LIST_VERSION {
        return Err(RegionError::Version(word(8)));
    }
    let count = word(12);
    let n = usize::try_from(count)
        .ok()
        .filter(|&n| n <= MAX_BUNDLES)
        .ok_or(RegionError::Count(count))?;
    if list[SLOT_AT + n * SLOT_LEN..].iter().any(|&b| b != 0) {
        return Err(RegionError::Reserved(count));
    }
    let mut placed: Vec<Placed> = Vec::with_capacity(n);
    for (i, slot) in (0u32..).zip(list[SLOT_AT..SLOT_AT + n * SLOT_LEN].chunks_exact(SLOT_LEN)) {
        let name = Name::from_field(&slot[..32]).map_err(|_| RegionError::Reserved(i))?;
        if slot[40..].iter().any(|&b| b != 0) {
            return Err(RegionError::Reserved(i));
        }
        let record = *records.iter().find(|r| r.name == name).ok_or(RegionError::Unknown(i))?;
        if placed.iter().any(|p| p.record.name == name) {
            return Err(RegionError::Repeat(i));
        }
        let mut b = [0u8; 8];
        b.copy_from_slice(&slot[32..40]);
        let start = u64::from_le_bytes(b);
        if start % ALIGN != 0 || start < LIST_LEN as u64 {
            return Err(RegionError::Start(i));
        }
        let end = bundle_len(&record).and_then(|len| start.checked_add(len));
        if end.is_none_or(|e| e > partition_len) {
            return Err(RegionError::Past(i));
        }
        let before = placed
            .last()
            .and_then(|p| bundle_len(&p.record).and_then(|len| p.start.checked_add(len)));
        if before.is_some_and(|b| start < b) {
            return Err(RegionError::Overlap(i));
        }
        placed.push(Placed { record, start });
    }
    Ok(placed)
}
