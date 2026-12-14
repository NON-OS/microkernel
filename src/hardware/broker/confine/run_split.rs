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

//! Find where a run goes in a run list kept sorted by start: the index of
//! the first run that starts at or above a given start. `partition_point`
//! does the same; it is outside the fragment the extraction translates, so
//! the two run lists that keep free ranges search through this indexed
//! binary search instead.

/// The index of the first run in `runs` that starts at or above `start`,
/// or the length when every run starts below it. For runs sorted by start,
/// every run before the index starts below `start` and every run from it
/// on starts at or above, as `partition_point(|&(s, _)| s < start)` gives.
pub(crate) fn split_by_start(runs: &[(u64, u64)], start: u64) -> usize {
    let mut lo = 0;
    let mut hi = runs.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if runs[mid].0 < start {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}
