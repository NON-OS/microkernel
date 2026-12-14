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

//! A model address space for MkMprotect (protect_range.rs Space): each
//! page as it stands, the frame it maps and its protection; every view
//! taken and every read counted, a view that finds no memory and a read
//! after which a frame moves, as a test asks; and the pages of the call it
//! was told before.

use std::cell::{Cell, RefCell};

use super::super::consts::PAGE_SIZE;
use super::super::protect_range::Space;
use super::super::protect_rule::PageNow;

pub(super) const BASE: u64 = 0x4000_0000;
const PAGE: u64 = PAGE_SIZE as u64;
const OK: Option<PageNow> = Some(PageNow { exec: false, held: false, relro: false });
pub(super) const EXEC: Option<PageNow> = Some(PageNow { exec: true, held: false, relro: false });

/// A model space: each page as it stands, its frame and its protection.
#[derive(Default)]
pub(super) struct Model {
    pub(super) pages: RefCell<Vec<(Option<PageNow>, u64, u32)>>,
    pub(super) told: RefCell<Vec<usize>>,
    pub(super) views: Cell<u64>,
    pub(super) reads: Cell<u64>,
    pub(super) no_memory: bool,
    pub(super) frame_moved_after: Option<(u64, usize)>,
    pub(super) unchanged: Cell<u32>,
    pub(super) to: u32,
}

/// Where the read was, and each page read with its frame, in a buffer
/// whose capacity is the room taken for the call.
type View = (u64, Vec<(Option<PageNow>, u64)>);

fn index(at: u64) -> usize {
    ((at - BASE) / PAGE) as usize
}

impl Space for Model {
    type View = View;

    fn view(&self, pages: u64) -> Option<View> {
        self.views.set(self.views.get() + 1);
        (!self.no_memory).then(|| (0, Vec::with_capacity(pages as usize)))
    }

    fn read(&self, view: &mut View, at: u64, count: u64, between: &dyn Fn(usize)) {
        let k = self.reads.replace(self.reads.get() + 1);
        let room = view.1.capacity();
        assert!(count as usize <= room, "a read fits the room taken for the call");
        let first = index(at);
        view.1.clear();
        for i in 0..count as usize {
            between(i);
            let (now, frame, _) = self.pages.borrow()[first + i];
            view.1.push((now, frame));
        }
        assert_eq!(view.1.capacity(), room, "a read takes no memory");
        if let Some((_, page)) = self.frame_moved_after.filter(|m| m.0 == k) {
            self.pages.borrow_mut()[page].1 += PAGE;
        }
        view.0 = at;
    }

    fn page(view: &View, i: usize) -> Option<PageNow> {
        view.1[i].0
    }

    fn change(&self, at: u64, count: u64, view: &View, between: &dyn Fn(usize)) -> usize {
        assert_eq!(at, view.0, "a chunk changes where it was read");
        let first = index(at);
        for i in 0..count as usize {
            between(i);
            let page = &mut self.pages.borrow_mut()[first + i];
            if page.1 != view.1[i].1 {
                return i;
            }
            page.2 = self.to;
        }
        count as usize
    }

    fn between(&self, i: usize) {
        self.told.borrow_mut().push(i);
    }

    fn unchanged(&self) {
        self.unchanged.set(self.unchanged.get() + 1);
    }
}

/// A model of `n` pages, each OK on its own frame, to be made `to`.
pub(super) fn model(n: u64, to: u32) -> Model {
    let pages = (0..n).map(|i| (OK, 0x10_0000 + i * PAGE, 0)).collect();
    Model { pages: RefCell::new(pages), to, ..Model::default() }
}

/// The pages the call changed.
pub(super) fn changed(m: &Model) -> Vec<usize> {
    let pages = m.pages.borrow();
    (0..pages.len()).filter(|&i| pages[i].2 == m.to).collect()
}
