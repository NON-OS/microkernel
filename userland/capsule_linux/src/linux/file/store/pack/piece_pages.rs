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

//! Which pieces of a whole a run of its pages lies in, and where in each:
//! pure, so the host proofs hold it.

use alloc::vec::Vec;
use core::ops::Range;

/// `pieces`, each its first page of the whole and how many pages it has,
/// in order: for each that holds any of `pages`, its index and those pages
/// as its own page numbers. None unless they cover every page asked, once.
pub fn split(pieces: &[(usize, usize)], pages: Range<usize>) -> Option<Vec<(usize, Range<usize>)>> {
    let mut out = Vec::new();
    let mut next = pages.start;
    for (i, &(first, count)) in pieces.iter().enumerate() {
        let held = first..first.checked_add(count)?;
        let (from, to) = (next.max(held.start), pages.end.min(held.end));
        if from >= to {
            continue;
        }
        if from != next {
            return None;
        }
        out.push((i, from - first..to - first));
        next = to;
    }
    (next == pages.end && !pages.is_empty()).then_some(out)
}
