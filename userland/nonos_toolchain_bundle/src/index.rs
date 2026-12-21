// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The table of a bundle, checked whole: an `Index` exists only for a
//! table whose every entry, payload and parent holds to the layout, so a
//! reader that has one never meets a bad entry.

use crate::entry::{decode, Entry};
use crate::error::BundleError;
use crate::header::table_len;
use crate::layout::{BODY_AT, CHUNK, ENTRY_LEN, HEADER_LEN, MAX_CHUNKS, NAME_AT, NAME_LEN};
use crate::name::Name;

/// A checked table.
#[derive(Clone, Copy, Debug)]
pub struct Index<'a> {
    pub(crate) table: &'a [u8],
    pub(crate) name: Name,
    pub(crate) count: u32,
    pub(crate) body_len: u64,
}

impl<'a> Index<'a> {
    /// The table at the start of `table`, of a body `body_len` bytes long:
    /// the length the reader holds for the bundle, never one read from it.
    ///
    /// # Errors
    ///
    /// The first rule of the layout the bundle breaks; it is refused whole.
    pub fn parse(table: &'a [u8], body_len: u64) -> Result<Index<'a>, BundleError> {
        let need = table_len(table)?;
        let table = table.get(..need).ok_or(BundleError::Short)?;
        let long = |at: usize| table.get(at..at + 8).and_then(|b| b.try_into().ok());
        let stated = long(16).map(u64::from_le_bytes).ok_or(BundleError::Short)?;
        let need64 = u64::try_from(need).map_err(|_| BundleError::Short)?;
        if stated != need64 {
            return Err(BundleError::TableLength(stated));
        }
        let body = long(BODY_AT).map(u64::from_le_bytes).ok_or(BundleError::Short)?;
        if body != body_len || body_len < need64 {
            return Err(BundleError::BodyLength(body));
        }
        if body_len.div_ceil(CHUNK) > MAX_CHUNKS {
            return Err(BundleError::Chunks(body_len.div_ceil(CHUNK)));
        }
        if table[NAME_AT + NAME_LEN..HEADER_LEN].iter().any(|&b| b != 0) {
            return Err(BundleError::Reserved(0));
        }
        let name = Name::from_field(&table[NAME_AT..NAME_AT + NAME_LEN])?;
        let count =
            u32::try_from((need - HEADER_LEN) / ENTRY_LEN).map_err(|_| BundleError::Short)?;
        let index = Index { table, name, count, body_len };
        let end = index.check(need64)?;
        if end != body_len {
            return Err(BundleError::BodyLength(body_len));
        }
        Ok(index)
    }

    #[must_use]
    pub fn name(&self) -> &Name {
        &self.name
    }

    #[must_use]
    pub fn len(&self) -> u32 {
        self.count
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    #[must_use]
    pub fn body_len(&self) -> u64 {
        self.body_len
    }

    #[must_use]
    /// The entry at `i`, in path order.
    pub fn get(&self, i: u32) -> Option<Entry<'a>> {
        (i < self.count).then(|| decode(self.raw(i), i).ok()).flatten()
    }

    #[must_use]
    /// The entry named `path`, found by halving the sorted table.
    pub fn find(&self, path: &str) -> Option<Entry<'a>> {
        self.search(path, self.count)
    }

    pub(crate) fn search(&self, path: &str, below: u32) -> Option<Entry<'a>> {
        let (mut lo, mut hi) = (0u32, below);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let e = self.get(mid)?;
            match e.path.cmp(path) {
                core::cmp::Ordering::Less => lo = mid + 1,
                core::cmp::Ordering::Greater => hi = mid,
                core::cmp::Ordering::Equal => return Some(e),
            }
        }
        None
    }

    pub(crate) fn raw(&self, i: u32) -> &'a [u8] {
        let at = HEADER_LEN + i as usize * ENTRY_LEN;
        self.table.get(at..at + ENTRY_LEN).unwrap_or(&[])
    }
}
