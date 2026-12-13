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

//! The words MkMprotect reads its range into (protect_view.rs), pure, so
//! kernel_proofs runs this file as the kernel does. The read stops at the
//! first page that is absent or held: that page refuses the call whatever
//! the pages after it hold (protect_rule.rs page_refusal), and the pages
//! before it are judged first, so the answer is the one a read of the whole
//! range gives. The memory taken grows with the pages read, never with the
//! length asked for.

use alloc::vec::Vec;

/// A 4 KiB leaf maps the page; its frame is the rest of the word.
pub(crate) const PRESENT: u64 = 1 << 0;
/// The leaf lets the program run the page.
pub(crate) const EXEC: u64 = 1 << 1;
/// Not the caller to change: a leaf larger than 4 KiB, the clock frame or
/// a device window.
pub(crate) const HELD: u64 = 1 << 2;
/// The frame bits of a word.
pub(crate) const FRAME: u64 = !0xFFF;

/// The words of up to `pages` pages, `leaf(i)` for page `i` in address
/// order, the last one the first page absent or held. None when there is
/// no memory for them.
pub(crate) fn read_leaves(pages: u64, mut leaf: impl FnMut(usize) -> u64) -> Option<Vec<u64>> {
    let mut leaves = Vec::new();
    for i in 0..pages as usize {
        let word = leaf(i);
        leaves.try_reserve(1).ok()?;
        leaves.push(word);
        if word & PRESENT == 0 || word & HELD != 0 {
            break;
        }
    }
    Some(leaves)
}

/// The frames of the present pages a surface may hold, sorted, in a buffer
/// the size of their count. None when there is no memory for it.
pub(crate) fn present_frames(leaves: &[u64]) -> Option<Vec<u64>> {
    let mine = |l: &&u64| **l & PRESENT != 0 && **l & HELD == 0;
    let mut frames = Vec::new();
    frames.try_reserve_exact(leaves.iter().filter(mine).count()).ok()?;
    frames.extend(leaves.iter().filter(mine).map(|l| l & FRAME));
    frames.sort_unstable();
    Some(frames)
}
