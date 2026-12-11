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
//! Recall: the records that hold words of a query, best first, taken only
//! from the partitions of the labels the caller is granted. The grants
//! pick the partitions before a word is looked up, so a label that is not
//! granted adds nothing to any score and no record of it is opened,
//! counted or returned, however the query is worded.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::label::{Label, RecordId};
use crate::part::words;
use crate::store::Store;

/// One record a recall found, and how many words of the query it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub label: Label,
    pub record: RecordId,
    pub score: u32,
}

impl Store {
    /// At most `k` records of the `granted` labels that hold a word of
    /// `query`: the highest score first, and of two with one score the
    /// newer first. A label named twice counts once.
    pub fn recall(&self, granted: &[Label], query: &[u8], k: usize) -> Vec<Hit> {
        let query: BTreeSet<Vec<u8>> = words(query).collect();
        let labels: BTreeSet<Label> = granted.iter().copied().collect();
        let mut hits: Vec<Hit> = labels
            .iter()
            .filter_map(|l| Some((*l, self.parts.get(l)?)))
            .flat_map(|(label, part)| {
                let found = part.scores(&query).into_iter();
                found.map(move |(record, score)| Hit { label, record, score })
            })
            .collect();
        hits.sort_by(|a, b| b.score.cmp(&a.score).then(b.record.cmp(&a.record)));
        hits.truncate(k);
        hits
    }
}
