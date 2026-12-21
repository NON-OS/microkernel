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

//! The hands of the stage books on the host: the lock is a borrow, a run a
//! record of its frames. A zero must land in a run claimed and not freed, a
//! free must find its run zeroed whole and free it once, or a test fails.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use super::stage::books::Books;
use super::stage::hands::{Hands, Note};
use super::stage_bounds::Pages;
use crate::memory::phys::allocator::FreeReport;
use crate::memory::phys::error::PhysAllocError;

pub(super) use super::host_promise::{pages, HostPromise, Run};

pub(super) type FreeWith = Box<dyn FnMut(u64, usize) -> FreeReport>;
pub(super) type Meddle = Box<dyn FnMut(&mut Books<HostPromise>)>;

pub(super) struct Host {
    pub books: Books<HostPromise>,
    /// Frames promised and not given back, by every open promise.
    pub promised: Rc<Cell<usize>>,
    pub refuse_promises: bool,
    pub runs: BTreeMap<u64, Run>,
    pub next: u64,
    pub refuse_claims: bool,
    /// A unit the kernel could not zero: outside the directmap.
    pub refuse_zero: bool,
    /// What a free answers once its checks pass; `Freed` when unset.
    pub free_with: Option<FreeWith>,
    pub lines: Vec<String>,
    pub pauses: usize,
    pub now: u64,
    /// Another thread at each pause: a kill, a take of a sibling.
    pub at_pause: Option<Meddle>,
    /// A yield of the search of a claim, before a run is taken.
    pub at_search: Option<Meddle>,
    /// Another CPU once a run is claimed, the lock of the books let go.
    pub at_claim: Option<Meddle>,
}

impl Hands for Host {
    type Promise = HostPromise;

    fn hold<R>(&mut self, f: impl FnOnce(&mut Books<HostPromise>) -> R) -> R {
        f(&mut self.books)
    }

    fn promise(&mut self, pages: Pages) -> Option<HostPromise> {
        (!self.refuse_promises).then(|| HostPromise::new(&self.promised, pages))
    }

    fn zero(&mut self, start: u64, from: usize, pages: usize) -> bool {
        let run = self.runs.get_mut(&start).expect("a zero lands in a claimed run");
        assert_eq!(run.frees, 0, "a zero written after the free of its run");
        assert!(pages <= 16, "a unit of {pages} frames");
        if !self.refuse_zero {
            run.zeroed[from..from + pages].iter_mut().for_each(|z| *z = true);
        }
        !self.refuse_zero
    }

    fn claim(&mut self, pages: Pages) -> Result<u64, PhysAllocError> {
        if let Some(mut m) = self.at_search.take() {
            m(&mut self.books);
        }
        if self.refuse_claims || self.promised.get() < pages.get() {
            return Err(PhysAllocError::OutOfMemory);
        }
        let start = self.next;
        self.next += (pages.get() as u64 + 1) * 4096;
        self.runs.insert(start, Run { zeroed: vec![false; pages.get()], frees: 0 });
        if let Some(mut m) = self.at_claim.take() {
            m(&mut self.books);
        }
        Ok(start)
    }

    fn free(&mut self, start: u64, pages: Pages) -> FreeReport {
        let pages = pages.get();
        let run = self.runs.get_mut(&start).expect("a free of a claimed run");
        assert_eq!(run.zeroed.len(), pages, "a free of the whole run");
        assert!(run.zeroed.iter().all(|&z| z), "a run freed before it was zeroed whole");
        run.frees += 1;
        assert_eq!(run.frees, 1, "a run freed twice");
        self.free_with.as_mut().map_or(FreeReport::Freed, |f| f(start, pages))
    }

    fn pause(&mut self) {
        self.pauses += 1;
        if let Some(mut m) = self.at_pause.take() {
            m(&mut self.books);
            self.at_pause = Some(m);
        }
    }

    fn second(&mut self) -> u64 {
        self.now
    }

    fn free_frames(&mut self) -> (usize, usize) {
        (1_000, 900)
    }

    fn line(&mut self, note: &Note) {
        self.lines.push(note.to_string());
    }
}
