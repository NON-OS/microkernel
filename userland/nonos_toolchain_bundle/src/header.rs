// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The header of a bundle: how long its table is, checked before the
//! table is read, and the payload boundary.

use crate::error::BundleError;
use crate::layout::{ALIGN, ENTRY_LEN, HEADER_LEN, MAGIC, MAX_ENTRIES, VERSION};

/// Bytes of header and table a bundle needs, read from its first
/// `HEADER_LEN` bytes, so a reader knows how much to read next.
///
/// # Errors
///
/// `Short`, `Magic`, `Version` or `Count`, as `Index::parse` would.
pub fn table_len(header: &[u8]) -> Result<usize, BundleError> {
    let word =
        |at: usize| header.get(at..at + 4).and_then(|b| b.try_into().ok()).map(u32::from_le_bytes);
    if header.get(..8) != Some(&MAGIC[..]) {
        return Err(if header.len() < HEADER_LEN {
            BundleError::Short
        } else {
            BundleError::Magic
        });
    }
    match word(8) {
        Some(VERSION) => {}
        Some(v) => return Err(BundleError::Version(v)),
        None => return Err(BundleError::Short),
    }
    let count = word(12).ok_or(BundleError::Short)?;
    if count > MAX_ENTRIES {
        return Err(BundleError::Count(count));
    }
    usize::try_from(count)
        .map(|n| HEADER_LEN + n * ENTRY_LEN)
        .map_err(|_| BundleError::Count(count))
}

/// `at` rounded up to the next payload boundary, None past u64.
pub(crate) fn align(at: u64) -> Option<u64> {
    at.checked_add(ALIGN - 1).map(|v| v & !(ALIGN - 1))
}
