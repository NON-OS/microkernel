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

use alloc::collections::BTreeMap;

use crate::error::MemoryError;
use crate::label::{Label, RecordId};
use crate::wipe::wipe;

/// One record key, scrubbed when it is dropped: forgetting removes it from
/// the table, and the drop overwrites the bytes it held.
struct Key([u8; 32]);

impl Drop for Key {
    fn drop(&mut self) {
        wipe(&mut self.0);
    }
}

/// Every record key, by label and then by record. A label with no records
/// left has no partition.
#[derive(Default)]
pub struct KeyTable {
    labels: BTreeMap<Label, BTreeMap<RecordId, Key>>,
    amnesic: bool,
}

impl KeyTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// The table of an amnesic session: it gives and erases keys as any
    /// other, and `seal_table` refuses it, so its keys exist only in this
    /// value and are wiped when it is dropped.
    pub fn amnesic() -> Self {
        Self { amnesic: true, ..Self::default() }
    }

    pub fn is_amnesic(&self) -> bool {
        self.amnesic
    }

    /// Gives `record` of `label` the key `entropy`, 32 bytes from the TPM.
    /// An all-zero key is refused, and so is a record that has one already:
    /// a second key for it would leave the first record sealed under a key
    /// that is gone, or two records under one.
    pub fn insert(
        &mut self,
        label: Label,
        record: RecordId,
        mut entropy: [u8; 32],
    ) -> Result<(), MemoryError> {
        if entropy.iter().all(|&b| b == 0) {
            return Err(MemoryError::NoEntropy);
        }
        let part = self.labels.entry(label).or_default();
        if part.contains_key(&record) {
            wipe(&mut entropy);
            return Err(MemoryError::Duplicate);
        }
        part.insert(record, Key(entropy));
        wipe(&mut entropy);
        Ok(())
    }

    /// The key of a record, if it has one.
    pub(crate) fn key(&self, label: Label, record: RecordId) -> Option<&[u8; 32]> {
        self.labels.get(&label)?.get(&record).map(|k| &k.0)
    }

    /// Erases the key of one record; true if it had one.
    pub fn forget(&mut self, label: Label, record: RecordId) -> bool {
        let Some(part) = self.labels.get_mut(&label) else { return false };
        let had = part.remove(&record).is_some();
        if part.is_empty() {
            self.labels.remove(&label);
        }
        had
    }

    /// Erases every key of a label; the number of records it held.
    pub fn forget_label(&mut self, label: Label) -> usize {
        self.labels.remove(&label).map_or(0, |part| part.len())
    }

    /// The number of records with a key, over every label.
    pub fn len(&self) -> usize {
        self.labels.values().map(BTreeMap::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.labels.is_empty()
    }

    /// Every record with its key, in label and then record order.
    pub(crate) fn entries(&self) -> impl Iterator<Item = (Label, RecordId, &[u8; 32])> {
        self.labels.iter().flat_map(|(l, part)| part.iter().map(move |(r, k)| (*l, *r, &k.0)))
    }

    /// Every key that remains, for a check that a forgotten record opens
    /// under none of them.
    pub fn each_key(&self) -> impl Iterator<Item = &[u8; 32]> {
        self.labels.values().flat_map(|part| part.values().map(|k| &k.0))
    }
}
