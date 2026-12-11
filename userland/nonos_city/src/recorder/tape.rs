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
//! The tape of the flight recorder: a log folded as it grows, with the city kept
//! every so many records, so any moment can be stood in again by taking the
//! last keyframe before it and folding forward. Seeking is exact: the city
//! at a moment is the city replaying the log to that moment gives. The
//! keyframes are thinned to every other one when there are too many, so a
//! long run costs a bounded number of copies.

use alloc::vec::Vec;

use nonos_eventlog::{records_after, LogError, HEADER_LEN};

use crate::world::City;

/// The most keyframes kept, and how many records apart they start.
pub const MAX_KEYS: usize = 48;
pub const FIRST_EVERY: u64 = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Key {
    /// Byte offset of the next record after this keyframe.
    pub(super) offset: usize,
    pub(super) city: City,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tape {
    pub(super) shift: u64,
    pub(super) keys: Vec<Key>,
    pub(super) every: u64,
    pub(super) head: Key,
    /// The time of the first record, the start of the tape.
    pub(super) first_ms: Option<u64>,
}

impl Tape {
    /// A tape for a log folded onto `base` (an empty city, or the city a
    /// fork starts from), its records' times moved on by `shift`.
    pub fn new(base: City, shift: u64) -> Tape {
        let head = Key { offset: HEADER_LEN, city: base };
        Tape { shift, keys: alloc::vec![head.clone()], every: FIRST_EVERY, head, first_ms: None }
    }

    /// The city at the end of the log.
    pub fn head(&self) -> &City {
        &self.head.city
    }

    /// The first and the last moment on the tape.
    pub fn span(&self) -> (u64, u64) {
        (self.first_ms.unwrap_or(self.head.city.t_ms), self.head.city.t_ms)
    }

    /// The records the city held before this log first: a fork parent.
    pub fn base_records(&self) -> u64 {
        self.keys[0].city.records
    }

    /// The keyframes kept now.
    pub fn keyframes(&self) -> usize {
        self.keys.len()
    }

    pub fn shift(&self) -> u64 {
        self.shift
    }

    /// Folds what `log` gained since the last call; how many records.
    pub fn catch_up(&mut self, log: &[u8]) -> Result<u32, LogError> {
        let mut after = records_after(log, self.head.offset);
        let mut folded = 0;
        while let Some(record) = after.next() {
            let record = record?;
            self.first_ms.get_or_insert(record.head.t_ms + self.shift);
            self.head.city.apply_shifted(&record, self.shift);
            self.head.offset = after.offset();
            folded += 1;
            if self.head.city.records.is_multiple_of(self.every) {
                self.keep();
            }
        }
        Ok(folded)
    }

    fn keep(&mut self) {
        self.keys.push(self.head.clone());
        if self.keys.len() > MAX_KEYS {
            let mut i = 0;
            self.keys.retain(|_| {
                i += 1;
                i % 2 == 1
            });
            self.every *= 2;
        }
    }

    /// The city after the log records 0 to `seq`, both included.
    pub fn at_record(&self, log: &[u8], seq: u64) -> City {
        let want = seq + 1 + self.keys[0].city.records;
        let from = self.keys.iter().rposition(|k| k.city.records <= want).unwrap_or(0);
        let mut key = self.keys[from].clone();
        let mut after = records_after(log, key.offset);
        while key.city.records < want {
            let Some(Ok(record)) = after.next() else { break };
            key.city.apply_shifted(&record, self.shift);
        }
        key.city
    }
}
