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

//! Frame bitmap scans: count of free bits, first free frame at or after a
//! start with wraparound, and the longest free run.

use super::view::Bits;

pub(in super::super) fn count_free_bits(bits: &Bits) -> usize {
    (0..bits.len()).filter(|&i| !bits.test(i)).count()
}

/// The first free frame at or after `start`, wrapping round the map.
pub(in super::super) fn find_first_free(bits: &Bits, start: usize) -> Option<usize> {
    let total = bits.len();
    (0..total).map(|offset| (start % total.max(1) + offset) % total).find(|&i| !bits.test(i))
}

/// The longest run of free frames.
pub(in super::super) fn largest_free_run(bits: &Bits) -> usize {
    let (mut best, mut run) = (0usize, 0usize);
    for i in 0..bits.len() {
        run = if bits.test(i) { 0 } else { run + 1 };
        best = best.max(run);
    }
    best
}
