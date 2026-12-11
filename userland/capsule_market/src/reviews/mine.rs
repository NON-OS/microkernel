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

//! The reviews written on this machine: one per app, the latest the person
//! wrote, in their own space that no review from another machine fills.

use alloc::vec::Vec;

use nonos_review::read;

use super::book::{Kept, NotPut};
use super::pool::Pool;
use super::writer::receipt_by;

/// The most apps this machine keeps a review of.
pub const MINE_MAX: usize = 128;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotMine {
    NotPut(NotPut),
    /// A review of each of `MINE_MAX` other apps is kept.
    Full,
}

/// The machine every review kept here is by: its review key, and the key
/// its install receipts are made with.
#[derive(Clone, Copy)]
pub struct Writer {
    pub key: [u8; 32],
    pub receipts: [u8; 32],
}

#[derive(Default)]
pub struct Mine {
    kept: Vec<Kept>,
    loaded: bool,
    writer: Option<Writer>,
}

impl Mine {
    /// A review written here, read and checked as any other; it takes the
    /// place of the one of its app, which it is written after.
    pub fn put(&mut self, bytes: &[u8]) -> Result<(), NotMine> {
        let review = read(bytes).map_err(|r| NotMine::NotPut(NotPut::Refused(r)))?;
        // Signed here and naming a receipt only this machine makes: a review
        // planted in the file is never shared as written here.
        let ours = self.writer.is_some_and(|w| {
            review.key == w.key
                && review.receipt == receipt_by(&w.receipts, &review.listing, &review.release)
        });
        if !ours {
            return Err(NotMine::NotPut(NotPut::Foreign));
        }
        let same = |k: &Kept| k.review.listing == review.listing;
        match self.kept.iter().position(same) {
            Some(at) => {
                self.kept.remove(at);
            }
            None if self.kept.len() >= MINE_MAX => return Err(NotMine::Full),
            None => {}
        }
        self.kept.push(Kept { review, bytes: Vec::from(bytes) });
        Ok(())
    }

    /// The machine the reviews kept here must be by.
    pub fn set_writer(&mut self, writer: Writer) {
        self.writer = Some(writer);
    }

    /// Put back what was kept of `listing` before a write the disk refused.
    pub fn put_back(&mut self, listing: &[u8], before: Option<&[u8]>) {
        self.kept.retain(|k| k.review.listing != listing);
        if let Some(bytes) = before {
            let _ = self.put(bytes);
        }
    }

    /// The review written here of `listing`, if there is one.
    pub fn of(&self, listing: &[u8]) -> Option<&Kept> {
        self.kept.iter().find(|k| k.review.listing == listing)
    }
}

impl Pool for Mine {
    fn loaded(&self) -> bool {
        self.loaded
    }

    fn reload(&mut self, records: &[&[u8]]) -> Vec<NotPut> {
        let taken = core::mem::take(&mut self.kept);
        self.loaded = true;
        let mut refused = Vec::new();
        for r in records {
            match self.put(r) {
                Ok(()) => {}
                Err(NotMine::NotPut(why)) => refused.push(why),
                Err(NotMine::Full) => refused.push(NotPut::Held),
            }
        }
        for k in taken {
            let _ = self.put(&k.bytes);
        }
        refused
    }

    fn records(&self) -> Vec<&[u8]> {
        self.kept.iter().map(|k| &k.bytes[..]).collect()
    }
}
