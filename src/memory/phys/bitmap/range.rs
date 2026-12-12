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

//! A run of frames marked or cleared together. A run that overflows or
//! reaches past the map is refused whole, with no bit changed.

use super::view::Bits;
use super::word_scan::run_all;

fn run(bits: &Bits, start: usize, count: usize) -> Option<core::ops::Range<usize>> {
    let end = start.checked_add(count)?;
    (end <= bits.len()).then_some(start..end)
}

pub(in super::super) fn set_bit_range(bits: &mut Bits, start: usize, count: usize) -> bool {
    let Some(r) = run(bits, start, count) else { return false };
    r.for_each(|i| bits.set(i));
    true
}

pub(in super::super) fn clear_bit_range(bits: &mut Bits, start: usize, count: usize) -> bool {
    let Some(r) = run(bits, start, count) else { return false };
    r.for_each(|i| bits.clear(i));
    true
}

/// Whether every frame of the run is in use; None for a run off the map.
/// Read a word at a time (word_scan.rs).
pub(in super::super) fn is_range_allocated(
    bits: &Bits,
    start: usize,
    count: usize,
) -> Option<bool> {
    let r = run(bits, start, count)?;
    Some(run_all(bits, r.start, r.len(), true))
}

/// The highest frame of the run in use; None when every frame of it is free
/// or the run is off the map. Read a word at a time from the top.
pub(in super::super) fn top_used(bits: &Bits, start: usize, count: usize) -> Option<usize> {
    let r = run(bits, start, count)?;
    let mut end = r.end;
    while end > r.start {
        let k = (end - 1) / 64;
        let lo = (k * 64).max(r.start);
        let hi = end - k * 64;
        let span = (u64::MAX >> (64 - hi)) & !((1u64 << (lo - k * 64)) - 1);
        let w = bits.word(k) & span;
        if w != 0 {
            return Some(k * 64 + 63 - w.leading_zeros() as usize);
        }
        end = lo;
    }
    None
}
