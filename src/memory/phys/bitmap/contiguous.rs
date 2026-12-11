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

//! Contiguous run search over the frame bitmap: `find_contiguous_free`
//! lowest first, and `find_contiguous_high` from the top.

use super::view::Bits;

/// The first index of `count` free frames in a row, lowest first.
pub(in super::super) fn find_contiguous_free(bits: &Bits, count: usize) -> Option<usize> {
    if count == 0 || count > bits.len() {
        return None;
    }
    let mut run_start = 0usize;
    let mut run_length = 0usize;
    for i in 0..bits.len() {
        if bits.test(i) {
            run_length = 0;
            continue;
        }
        if run_length == 0 {
            run_start = i;
        }
        run_length += 1;
        if run_length >= count {
            return Some(run_start);
        }
    }
    None
}

/// The first index of `count` free frames in a row, highest first.
pub(in super::super) fn find_contiguous_high(bits: &Bits, count: usize) -> Option<usize> {
    if count == 0 || count > bits.len() {
        return None;
    }
    let mut run_length = 0usize;
    for i in (0..bits.len()).rev() {
        if bits.test(i) {
            run_length = 0;
            continue;
        }
        run_length += 1;
        if run_length >= count {
            return Some(i);
        }
    }
    None
}
