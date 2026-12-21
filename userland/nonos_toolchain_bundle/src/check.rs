// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The rules that need the whole table: order, parents, parts that name
//! their own bundle, and payloads that follow one another inside the body.

use crate::entry::decode;
use crate::error::BundleError;
use crate::header::align;
use crate::index::Index;
use crate::layout::{Kind, ALIGN};
use crate::path;

impl Index<'_> {
    /// Where the last payload ends, or the table when there is none.
    pub(crate) fn check(&self, table_end: u64) -> Result<u64, BundleError> {
        let mut cursor = align(table_end).ok_or(BundleError::Payload(0))?;
        let mut end = table_end;
        let mut before: Option<&str> = None;
        for i in 0..self.count {
            let e = decode(self.raw(i), i)?;
            if before.is_some_and(|b| b >= e.path) {
                return Err(BundleError::Order(i));
            }
            if let Some(dir) = path::parent(e.path) {
                let held = self.search(dir, i).is_some_and(|p| p.kind == Kind::Directory);
                if !held {
                    return Err(BundleError::Parent(i));
                }
            }
            if e.kind == Kind::Part && e.path == self.name.as_str() {
                return Err(BundleError::Part(i));
            }
            if e.kind == Kind::File {
                let stop = e.offset.checked_add(e.len).filter(|&s| s <= self.body_len);
                let stop = stop.filter(|_| e.offset % ALIGN == 0 && e.offset >= cursor);
                end = stop.ok_or(BundleError::Payload(i))?;
                cursor = align(end).ok_or(BundleError::Payload(i))?;
            }
            before = Some(e.path);
        }
        Ok(end)
    }
}
