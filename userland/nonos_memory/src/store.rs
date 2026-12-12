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
//! The record store: what is remembered, each record sealed under a key
//! of its own and kept, with its words, in the partition of its label.
//! The store draws no randomness; the caller hands in a key and a nonce
//! from the TPM for each record.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use nonos_seal::NONCE_LEN;

use crate::error::MemoryError;
use crate::keys::KeyTable;
use crate::label::{Label, RecordId};
use crate::part::Part;
use crate::record::{open, seal, Header, OVERHEAD};

#[derive(Default)]
pub struct Store {
    pub(crate) keys: KeyTable,
    pub(crate) parts: BTreeMap<Label, Part>,
    pub(crate) next: u64,
}

impl Store {
    pub fn new() -> Self {
        Self::default()
    }

    /// The store of an amnesic session: its key table is never sealed.
    pub fn amnesic() -> Self {
        Self { keys: KeyTable::amnesic(), ..Self::default() }
    }

    /// Remembers `text` under `label`: gives it the next record id and the
    /// key `key`, seals it with `nonce`, and indexes its words. Nothing is
    /// kept when the key or the nonce is refused.
    pub fn remember(
        &mut self,
        label: Label,
        text: &[u8],
        key: [u8; 32],
        nonce: &[u8; NONCE_LEN],
    ) -> Result<RecordId, MemoryError> {
        let record = RecordId(self.next);
        let after = self.next.checked_add(1).ok_or(MemoryError::Exhausted)?;
        self.keys.insert(label, record, key)?;
        let mut blob = vec![0u8; text.len() + OVERHEAD];
        match seal(&self.keys, Header { label, record }, nonce, text, &mut blob) {
            Ok(n) => blob.truncate(n),
            Err(e) => {
                self.keys.forget(label, record);
                return Err(e);
            }
        }
        self.parts.entry(label).or_default().add(record, text, blob);
        self.next = after;
        Ok(record)
    }

    /// The text of a record, opened under its key; `NoKey` for a record
    /// that was never kept or was forgotten.
    pub fn read(&self, label: Label, record: RecordId) -> Result<Vec<u8>, MemoryError> {
        let blob = self.parts.get(&label).and_then(|p| p.blobs.get(&record));
        let blob = blob.ok_or(MemoryError::NoKey)?;
        let mut out = vec![0u8; blob.len()];
        let (_, n) = open(&self.keys, blob, &mut out)?;
        out.truncate(n);
        Ok(out)
    }

    /// Forgets one record: its key, its sealed bytes and its words.
    pub fn forget(&mut self, label: Label, record: RecordId) -> bool {
        let had = self.keys.forget(label, record);
        if let Some(part) = self.parts.get_mut(&label) {
            part.remove(record);
            if part.blobs.is_empty() {
                self.parts.remove(&label);
            }
        }
        had
    }

    /// Forgets a label whole; the number of records it held.
    pub fn forget_label(&mut self, label: Label) -> usize {
        self.parts.remove(&label);
        self.keys.forget_label(label)
    }

    /// The key table, to seal with `seal_table`.
    pub fn keys(&self) -> &KeyTable {
        &self.keys
    }

    /// The number of records kept, over every label.
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
}
