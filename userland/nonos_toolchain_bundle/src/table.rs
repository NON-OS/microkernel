// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A checked table a reader keeps: the bytes `Index::parse` admitted, held
//! with what it found, so a reader that serves many lookups from one table
//! checks it once. A `Table` is made only by `parse`, so every `Index` it
//! gives is one the parser admitted.

use alloc::vec::Vec;

use crate::error::BundleError;
use crate::index::Index;
use crate::name::Name;

#[derive(Debug)]
pub struct Table {
    bytes: Vec<u8>,
    name: Name,
    count: u32,
    body_len: u64,
}

impl Table {
    /// `bytes`, the table of a body `body_len` bytes long, checked whole;
    /// any bytes past the table are dropped.
    ///
    /// # Errors
    ///
    /// The refusal `Index::parse` gives the table.
    pub fn parse(mut bytes: Vec<u8>, body_len: u64) -> Result<Table, BundleError> {
        let (name, count, used) = {
            let index = Index::parse(&bytes, body_len)?;
            (*index.name(), index.len(), index.table.len())
        };
        bytes.truncate(used);
        bytes.shrink_to_fit();
        Ok(Table { bytes, name, count, body_len })
    }

    /// The index of the checked table, rebuilt without checking it again.
    #[must_use]
    pub fn index(&self) -> Index<'_> {
        Index { table: &self.bytes, name: self.name, count: self.count, body_len: self.body_len }
    }

    /// Bytes the table holds, as a reader counts it against its budget:
    /// all it holds of the heap, the bytes past the table given back.
    #[must_use]
    pub fn held(&self) -> usize {
        self.bytes.capacity()
    }
}
