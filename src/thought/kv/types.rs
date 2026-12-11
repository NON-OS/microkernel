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

//! The pool of physical pages and a thought view of them.

use alloc::vec;
use alloc::vec::Vec;

/// A physical page, an index into the pool.
pub type PageId = u32;

/// The most thoughts that may share one page. A fork that would pass it is
/// refused rather than wrapping a count.
pub const MAX_SHARE: u16 = u16::MAX;

/// Every physical page share count, 0 for a free page, and the free
/// pages to hand out, lowest last so the pool fills from page 0.
pub struct Pool {
    pub refs: Vec<u16>,
    pub free: Vec<PageId>,
}

impl Pool {
    /// A pool of `pages` free pages.
    pub fn new(pages: u32) -> Pool {
        Pool { refs: vec![0; pages as usize], free: (0..pages).rev().collect() }
    }

    /// Pages no thought holds.
    pub fn free_pages(&self) -> usize {
        self.free.len()
    }

    /// The share count of `p`, 0 outside the pool.
    pub fn shares(&self, p: PageId) -> u16 {
        if (p as usize) < self.refs.len() {
            self.refs[p as usize]
        } else {
            0
        }
    }
}

/// The working memory of a thought: its logical page `i` is physical page
/// `pages[i]`. A `Kv` holds one share of each page it names, and only this
/// rule makes one (`fork`, `append`), so every page it names is in the pool.
#[derive(Debug, PartialEq, Eq)]
pub struct Kv {
    pub(super) pages: Vec<PageId>,
}

impl Kv {
    pub const EMPTY: Kv = Kv { pages: Vec::new() };

    /// The physical page behind each logical page, in order.
    pub fn pages(&self) -> &[PageId] {
        &self.pages
    }
}

/// Why a call changed nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KvError {
    /// No free page for a new or copied page.
    Full,
    /// A page is already shared `MAX_SHARE` times.
    Shared,
    /// The logical page is past the end of the thought.
    Past,
}
