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

//! A hole of the IOVA space carved at a unit boundary, pure:
//! kernel_proofs::iova_space. A grant on a remapping unit with leaves wider
//! than a frame takes its IOVA on a leaf boundary; a hole is used when an
//! aligned run of the length fits in it, and what is left either side of
//! the run stays a hole, in order.

use super::iova_holes::Holes;

/// `at` rounded up to a multiple of `unit`, a power of two.
pub(super) const fn align_up(at: u64, unit: u64) -> Option<u64> {
    match at.checked_add(unit - 1) {
        Some(x) => Some(x & !(unit - 1)),
        None => None,
    }
}

/// The first hole an aligned run of `length` fits in, carved out of it.
pub(super) fn take_aligned_hole(holes: &mut Holes, length: u64, unit: u64) -> Option<u64> {
    let mut j = 0;
    while j < holes.len() {
        let (start, end) = holes[j];
        if let Some(at) = align_up(start, unit) {
            if let Some(stop) = at.checked_add(length) {
                if stop <= end && length != 0 {
                    holes.remove(j);
                    if stop < end {
                        holes.insert(j, (stop, end));
                    }
                    if start < at {
                        holes.insert(j, (start, at));
                    }
                    return Some(at);
                }
            }
        }
        j += 1;
    }
    None
}
