// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A region laid out by the build: the list, then each bundle on the
//! boundary after it, read back by the one parser.

use alloc::vec::Vec;

use crate::header::align;
use crate::record::Record;
use crate::region::{bundle_len, parse_list, Placed, LIST_LEN, LIST_MAGIC, LIST_VERSION, SLOT_LEN};
use crate::region_error::RegionError;

/// The list placing `records`, sorted by name, and the length of the
/// region that holds them.
///
/// # Errors
///
/// The refusal the parser gives the list: more bundles than a kernel
/// holds records for, or a name that repeats.
pub fn lay_out(records: &[Record]) -> Result<(Vec<u8>, Vec<Placed>, u64), RegionError> {
    let count = u32::try_from(records.len()).map_err(|_| RegionError::Count(u32::MAX))?;
    let mut sorted: Vec<Record> = records.to_vec();
    sorted.sort_by(|a, b| a.name.as_str().cmp(b.name.as_str()));
    let mut list = Vec::with_capacity(LIST_LEN);
    list.extend_from_slice(&LIST_MAGIC);
    list.extend_from_slice(&LIST_VERSION.to_le_bytes());
    list.extend_from_slice(&count.to_le_bytes());
    let mut cursor = LIST_LEN as u64;
    for (i, record) in (0u32..).zip(&sorted) {
        let len = bundle_len(record).ok_or(RegionError::Past(i))?;
        let mut slot = [0u8; SLOT_LEN];
        slot[..32].copy_from_slice(record.name.field());
        slot[32..40].copy_from_slice(&cursor.to_le_bytes());
        list.extend_from_slice(&slot);
        cursor = cursor.checked_add(len).and_then(align).ok_or(RegionError::Past(i))?;
    }
    list.resize(LIST_LEN, 0);
    let placed = parse_list(&list, cursor, &sorted)?;
    Ok((list, placed, cursor))
}
