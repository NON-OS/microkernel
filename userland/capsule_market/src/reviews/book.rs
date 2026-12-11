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

//! The reviews this machine read from others: each read and checked whole
//! (nonos_review), one per listing and key, taken only for a release the
//! market lists. A receipt is not checked: only its writer can. The pool is
//! bounded and drops the first to arrive, so a flood pushes old reviews out
//! but never closes the pool (abi/review.md 5).

use alloc::vec::Vec;

use nonos_review::{read, Refused, Review};

/// All of a listing fit one answer at the largest record (get_reviews.rs).
pub const PER_LISTING: usize = 40;
pub const TOTAL: usize = 512;

pub struct Kept {
    pub review: Review,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotPut {
    Refused(Refused),
    /// The market lists no such release of that listing.
    Unlisted,
    /// Its key has a review of that listing written as late or later.
    Held,
    /// Kept as written here, not by the key and receipts of this machine.
    Foreign,
}

/// The reviews kept, in the order they arrived, the first first.
#[derive(Default)]
pub struct Book {
    kept: Vec<Kept>,
    /// The file of earlier boots was read, so writing the book keeps them.
    loaded: bool,
}

impl Book {
    /// A review from a peer, kept only for a release `listed` says the
    /// market lists under that listing.
    pub fn put(
        &mut self,
        bytes: &[u8],
        listed: impl Fn(&[u8], &[u8; 32]) -> bool,
    ) -> Result<(), NotPut> {
        let review = read(bytes).map_err(NotPut::Refused)?;
        if !listed(&review.listing, &review.release) {
            return Err(NotPut::Unlisted);
        }
        self.keep(bytes, review)
    }

    /// The reviews of an earlier boot, in the order they arrived, each read
    /// and checked again, put back before the ones taken this boot ahead of
    /// them. Their listings may come from a catalogue not loaded yet, so
    /// that is not asked. What each refused record was refused for is given.
    /// A review taken early that its key wrote over in the file goes.
    pub fn reload(&mut self, records: &[&[u8]]) -> Vec<NotPut> {
        let taken = core::mem::take(&mut self.kept);
        self.loaded = true;
        let mut refused = Vec::new();
        for r in records {
            if let Err(why) = read(r).map_err(NotPut::Refused).and_then(|v| self.keep(r, v)) {
                refused.push(why);
            }
        }
        for k in taken {
            let _ = self.keep(&k.bytes, k.review);
        }
        refused
    }

    fn keep(&mut self, bytes: &[u8], review: Review) -> Result<(), NotPut> {
        let listing = |k: &Kept| k.review.listing == review.listing;
        if let Some(at) = self.kept.iter().position(|k| listing(k) && k.review.key == review.key) {
            if self.kept.get(at).is_some_and(|k| k.review.written_at >= review.written_at) {
                return Err(NotPut::Held);
            }
            self.kept.remove(at);
        }
        if self.kept.iter().filter(|k| listing(k)).count() >= PER_LISTING {
            if let Some(first) = self.kept.iter().position(listing) {
                self.kept.remove(first);
            }
        }
        if self.kept.len() >= TOTAL {
            self.kept.remove(0);
        }
        self.kept.push(Kept { review, bytes: Vec::from(bytes) });
        Ok(())
    }

    /// The reviews of `listing`, the last to arrive first.
    pub fn of(&self, listing: &[u8]) -> Vec<&Kept> {
        self.kept.iter().rev().filter(|k| k.review.listing == listing).collect()
    }

    /// Whether the reviews of earlier boots are in the book, so that the
    /// file may be written whole without losing them.
    pub fn loaded(&self) -> bool {
        self.loaded
    }

    /// Every record kept, in the order they arrived, for the file.
    pub fn records(&self) -> Vec<&[u8]> {
        self.kept.iter().map(|k| &k.bytes[..]).collect()
    }
}
