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

//! The hashes and the chunks `MkToolchainRead` serves (adr/0024), pure, so
//! `kernel_proofs` holds the rules: a chunk is held and answered only once
//! its bytes passed the check, in the buffer they were checked in; a bundle
//! whose hashes or a chunk fail is refused for the boot and loses every
//! chunk held; a refused bundle is never answered, from the cache or the
//! disk. The kernel keeps one `Shelf` under a lock it never holds across a
//! disk read or a hash, so each step asks the book again.

use super::book::{Book, Look};
use super::cache::Cache;
use super::checked::Checked;

/// The book of hashes and the cache of chunks of the bundles of the list.
pub(crate) struct Shelf<H> {
    book: Book<H>,
    cache: Cache,
}

/// What a chunk finds before the disk is asked.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Found<'a> {
    /// Held, checked when it was put.
    Hit(&'a [u8]),
    /// Not held: read it, check it and `settle` it.
    Miss,
    /// The bundle is refused for the boot.
    Refused,
}

/// The bundle is refused; `first` when this step refused it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Refused {
    pub(crate) first: bool,
}

impl<H: Clone> Shelf<H> {
    pub(crate) fn new(bundles: usize) -> Self {
        Shelf { book: Book::new(bundles), cache: Cache::new() }
    }

    /// Thread `caller` asks to read the hashes of bundle `i`: Unread when
    /// it is to read them, now marked Reading by it; else what the book
    /// holds. `dead` names a claimant the caller found dead.
    pub(crate) fn claim_hashes(&mut self, i: usize, caller: u32, dead: Option<u32>) -> Look<H> {
        self.book.claim(i, caller, dead)
    }

    /// The read of the hashes by `caller` failed; another may read them.
    pub(crate) fn release_hashes(&mut self, i: usize, caller: u32) {
        self.book.release(i, caller);
    }

    /// Thread `pid` died: its claims are given back.
    pub(crate) fn forget(&mut self, pid: u32) {
        self.book.forget(pid);
    }

    /// Hashes read by a claim: `matched` when they matched the root,
    /// which holds them; None refuses the bundle.
    pub(crate) fn settle_hashes(&mut self, i: usize, matched: Option<H>) -> Result<H, Refused> {
        let Some(hashes) = matched else {
            return Err(self.refuse(i));
        };
        match self.book.hold(i, hashes) {
            Look::Held(held) => Ok(held),
            _ => Err(Refused { first: false }),
        }
    }

    /// Chunk `chunk` of bundle `i`, from the cache when held.
    pub(crate) fn find(&self, i: usize, chunk: u64) -> Found<'_> {
        if matches!(self.book.look(i), Look::Refused) {
            return Found::Refused;
        }
        self.cache.get(i, chunk).map_or(Found::Miss, Found::Hit)
    }

    /// A chunk read and checked outside the lock. Held and answered when
    /// the hashes of the bundle are held and it passed; one that failed
    /// refuses the bundle.
    pub(crate) fn settle(
        &mut self,
        i: usize,
        chunk: u64,
        checked: Option<Checked>,
    ) -> Result<&[u8], Refused> {
        if !matches!(self.book.look(i), Look::Held(_)) {
            return Err(Refused { first: false });
        }
        let Some(checked) = checked else {
            return Err(self.refuse(i));
        };
        Ok(self.cache.put(i, chunk, checked.into_bytes()))
    }

    /// Whether any chunk of bundle `i` is held, for the proofs.
    #[cfg(test)]
    pub(crate) fn holds(&self, i: usize) -> bool {
        self.cache.holds(i)
    }

    fn refuse(&mut self, i: usize) -> Refused {
        let first = self.book.refuse(i);
        self.cache.forget(i);
        Refused { first }
    }
}
