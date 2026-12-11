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

//! `recall`: the records a thought may see, chosen before any ranking.

use alloc::vec::Vec;

use super::types::{Grants, Label};

/// Which of a store records a recall may rank, by index, and how many it
/// passed over. Only records whose label is granted are kept; the query is
/// not an input, so no wording of it reaches the records of another label.
#[derive(Debug, PartialEq, Eq)]
pub struct Recalled {
    pub kept: Vec<usize>,
    pub refused: usize,
}

/// The records of `labels` (one label per record, in store order) that `g`
/// covers.
pub fn recall(g: &Grants, labels: &[Label]) -> Recalled {
    let mut kept = Vec::new();
    let mut refused = 0;
    let mut i = 0;
    while i < labels.len() {
        if g.covers(labels[i]) {
            kept.push(i);
        } else {
            refused += 1;
        }
        i += 1;
    }
    Recalled { kept, refused }
}
