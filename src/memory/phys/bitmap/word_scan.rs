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

//! The run search from the top, one 64-bit word of the map at a time, in
//! stretches: `scan_high` reads at most `words` words and answers where the
//! search stands, so a caller can let the lock of the allocator go between
//! two stretches and carry on. `run_all` asks whether a run is all in use
//! or all free the same way.

use super::view::Bits;

/// Where a search from the top stands: every bit at or above `top` is read,
/// and `run` of them, just above `top`, are free in a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Cursor {
    top: usize,
    run: usize,
}

impl Cursor {
    /// A search of a map of `len` bits, nothing read yet.
    pub(in super::super) const fn start(len: usize) -> Self {
        Cursor { top: len, run: 0 }
    }

    /// A search that goes on below bit `at`, as if bit `at` were in use.
    pub(in super::super) const fn below(at: usize) -> Self {
        Cursor { top: at, run: 0 }
    }
}

/// What one stretch of a search came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Scan {
    /// The lowest index of the highest `count` free frames in a row.
    Found(usize),
    /// The stretch read its words; the search goes on from here.
    More(Cursor),
    /// No run of `count` free frames below where the search started.
    Done,
}

/// The `n` low bits of a word, for `n` up to 64.
const fn low(n: usize) -> u64 {
    if n >= 64 {
        !0
    } else {
        (1u64 << n) - 1
    }
}

/// Go on with the search `at` for `count` free frames in a row, highest
/// first, reading at most `words` words. The answer is the one a scan of
/// one bit at a time from the same place gives.
pub(in super::super) fn scan_high(bits: &Bits, count: usize, at: Cursor, words: usize) -> Scan {
    if count == 0 || count > bits.len() {
        return Scan::Done;
    }
    let (mut top, mut run) = (at.top.min(bits.len()), at.run);
    for _ in 0..words {
        if top == 0 {
            return Scan::Done;
        }
        let k = (top - 1) / 64;
        let lo = k * 64;
        let used = bits.word(k);
        let mut p = top - lo;
        while p > 0 {
            let under = used & low(p);
            let bottom = if under == 0 { 0 } else { 64 - under.leading_zeros() as usize };
            run += p - bottom;
            if run >= count {
                return Scan::Found(lo + bottom + run - count);
            }
            if under == 0 {
                break;
            }
            run = 0;
            p = bottom - 1;
        }
        top = lo;
    }
    if top == 0 {
        return Scan::Done;
    }
    Scan::More(Cursor { top, run })
}

/// Whether every bit of `[start, start + count)` is `set` (in use) or every
/// one clear (free); the run must lie in the map.
pub(in super::super) fn run_all(bits: &Bits, start: usize, count: usize, set: bool) -> bool {
    let end = start.saturating_add(count).min(bits.len());
    let mut i = start;
    while i < end {
        let k = i / 64;
        let mask = low((end - k * 64).min(64)) & !low(i - k * 64);
        let w = bits.word(k) & mask;
        if (set && w != mask) || (!set && w != 0) {
            return false;
        }
        i = (k + 1) * 64;
    }
    true
}
