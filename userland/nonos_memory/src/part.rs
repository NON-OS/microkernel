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
//! The record keys, one partition per label.
//! One label of the store: its sealed records and its word index. A label
//! has a partition of its own, so a recall that is not granted the label
//! never touches its words, and forgetting the label drops both at once.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use crate::label::RecordId;

/// The words of a text: runs of letters and digits, ASCII letters made
/// lower case, a byte above ASCII kept as part of its word. One letter
/// alone is not a word.
pub(crate) fn words(text: &[u8]) -> impl Iterator<Item = Vec<u8>> + '_ {
    text.split(|b| !(b.is_ascii_alphanumeric() || *b >= 0x80))
        .filter(|w| w.len() > 1)
        .map(|w| w.to_ascii_lowercase())
}

#[derive(Default)]
pub(crate) struct Part {
    pub blobs: BTreeMap<RecordId, Vec<u8>>,
    index: BTreeMap<Vec<u8>, BTreeSet<RecordId>>,
}

impl Part {
    /// Keeps the sealed `blob` of `record` and indexes the words of `text`.
    pub fn add(&mut self, record: RecordId, text: &[u8], blob: Vec<u8>) {
        for w in words(text) {
            self.index.entry(w).or_default().insert(record);
        }
        self.blobs.insert(record, blob);
    }

    /// Drops the record and every index entry that names it; true if it
    /// was there.
    pub fn remove(&mut self, record: RecordId) -> bool {
        self.index.retain(|_, held| {
            held.remove(&record);
            !held.is_empty()
        });
        self.blobs.remove(&record).is_some()
    }

    /// How many of the `query` words each record holds, for the records
    /// that hold any.
    pub fn scores(&self, query: &BTreeSet<Vec<u8>>) -> BTreeMap<RecordId, u32> {
        let mut out = BTreeMap::new();
        for held in query.iter().filter_map(|w| self.index.get(w)) {
            for record in held {
                *out.entry(*record).or_insert(0) += 1;
            }
        }
        out
    }
}
