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

//! Insert one run into a run list at an index, the tail moved up one place.
//! `Vec::insert` does the same; the library model the extraction pins reads
//! `insert` as an overwrite, so the two run lists that keep free ranges
//! insert through this indexed loop, whose every step the model reads as
//! the machine runs it.

extern crate alloc;

use alloc::vec::Vec;

/// Put `run` at index `at`, every run from `at` on moved one place up.
/// Panics when `at` is past the end, as `Vec::insert` does.
pub(crate) fn insert_at(runs: &mut Vec<(u64, u64)>, at: usize, run: (u64, u64)) {
    assert!(at <= runs.len());
    runs.push(run);
    let mut j = runs.len() - 1;
    while j > at {
        let below = runs[j - 1];
        runs[j - 1] = runs[j];
        runs[j] = below;
        j -= 1;
    }
}
