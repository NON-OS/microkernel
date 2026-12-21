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

//! The frames of a run on the host: a promise that counts itself in the
//! ledger of its host and leaves it when dropped, as the kernel promise gives
//! its frames back on drop, the record of a claimed run, and a fresh host.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use super::host::Host;
use super::stage::books::Books;
use super::stage_bounds::Pages;

pub(super) fn pages(n: usize) -> Pages {
    Pages::new(n).expect("1 to IMAGE_PAGES_MAX frames")
}

pub(super) struct Run {
    pub zeroed: Vec<bool>,
    pub frees: u32,
}

/// Frames promised to one run; given back once, when dropped.
pub(super) struct HostPromise {
    pages: usize,
    ledger: Rc<Cell<usize>>,
}

impl HostPromise {
    pub fn new(ledger: &Rc<Cell<usize>>, pages: Pages) -> Self {
        ledger.set(ledger.get() + pages.get());
        HostPromise { pages: pages.get(), ledger: Rc::clone(ledger) }
    }
}

impl Drop for HostPromise {
    fn drop(&mut self) {
        let left = self.ledger.get().checked_sub(self.pages).expect("a promise given back twice");
        self.ledger.set(left);
    }
}

impl Host {
    pub fn new() -> Self {
        Host {
            books: Books::new(),
            promised: Rc::new(Cell::new(0)),
            refuse_promises: false,
            runs: BTreeMap::new(),
            next: 0x4000_0000,
            refuse_claims: false,
            refuse_zero: false,
            free_with: None,
            lines: Vec::new(),
            pauses: 0,
            now: 100,
            at_pause: None,
            at_search: None,
            at_claim: None,
        }
    }

    pub fn freed(&self) -> usize {
        self.runs.values().filter(|r| r.frees == 1).count()
    }
}
