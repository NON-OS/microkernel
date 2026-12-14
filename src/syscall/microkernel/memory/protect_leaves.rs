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
//! range gives. The memory is taken once, for one chunk, before the call
//! judges anything (Room::new); every read after that takes none, so no
//! read can run short once a page has changed.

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
/// In `frames`: a surface holds this frame.
const SURFACE: u64 = 1 << 0;

/// The memory of the reads of one call: the word of each page read, and
/// the frames of the present ones, sorted, each marked when a surface
/// holds it.
pub(crate) struct Room {
    leaves: Vec<u64>,
    frames: Vec<u64>,
}

impl Room {
    /// Room for reads of up to `pages` pages. None when there is no memory.
    pub(crate) fn new(pages: u64) -> Option<Self> {
        let (mut leaves, mut frames) = (Vec::new(), Vec::new());
        leaves.try_reserve_exact(pages as usize).ok()?;
        frames.try_reserve_exact(pages as usize).ok()?;
        Some(Self { leaves, frames })
    }

    /// The words of up to `pages` pages, `leaf(i)` for page `i` in address
    /// order, the last one the first page absent or held, and the frames of
    /// the present pages a surface may hold, none marked yet. A page past
    /// the room is not read, so it is judged absent and refuses the call:
    /// a read never takes memory.
    pub(crate) fn read(&mut self, pages: u64, mut leaf: impl FnMut(usize) -> u64) {
        self.leaves.clear();
        self.frames.clear();
        let room = self.leaves.capacity().min(self.frames.capacity());
        for i in 0..(pages as usize).min(room) {
            let word = leaf(i);
            self.leaves.push(word);
            if word & PRESENT == 0 || word & HELD != 0 {
                break;
            }
            self.frames.push(word & FRAME);
        }
        self.frames.sort_unstable();
    }

    /// The words read.
    pub(crate) fn leaves(&self) -> &[u64] {
        &self.leaves
    }

    /// A surface holds `frame`: every entry of it is marked.
    pub(crate) fn mark(&mut self, frame: u64) {
        let frame = frame & FRAME;
        let first = self.frames.partition_point(|f| f & FRAME < frame);
        for f in self.frames[first..].iter_mut().take_while(|f| **f & FRAME == frame) {
            *f |= SURFACE;
        }
    }

    /// Whether a surface holds `frame`, as marked since the read.
    pub(crate) fn held(&self, frame: u64) -> bool {
        let frame = frame & FRAME;
        let first = self.frames.partition_point(|f| f & FRAME < frame);
        self.frames.get(first).is_some_and(|f| f & FRAME == frame && f & SURFACE != 0)
    }
}
