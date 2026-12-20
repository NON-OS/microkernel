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
//! The pages of the release in fetch, joined in order. Settle sends the
//! first page as the answer to FETCH RELEASE and each next one to FETCH
//! PAGE; a page out of place, or a total that moves, ends the fetch.

use alloc::vec::Vec;

use nonos_settle_proto::{Fetch, Page};

use super::plan::Plan;
use super::rows::{Ask, Row};

/// What a page answered does to the fetch.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Paged {
    More(Ask),
    Whole(Row, Vec<u8>),
    Ended,
}

impl Plan {
    /// The page answered, or the fetch failed (None).
    pub fn on_page(&mut self, page: Option<Page>) -> Paged {
        let (Some(row), Some(page)) = (self.fetching.as_ref(), page) else {
            return self.end();
        };
        let at = usize::try_from(page.offset).ok();
        let Some(total) = usize::try_from(page.total).ok() else { return self.end() };
        let moved = !self.got.is_empty() && total != self.total;
        if at != Some(self.got.len()) || page.bytes.is_empty() || moved {
            return self.end();
        }
        let release_hash = row.listed.release_hash;
        self.total = total;
        self.got.extend_from_slice(&page.bytes);
        if self.got.len() < self.total {
            return match u32::try_from(self.got.len()) {
                Ok(offset) => Paged::More(Ask::Fetch(Fetch::Page { release_hash, offset })),
                Err(_) => self.end(),
            };
        }
        match (self.fetching.take(), self.got.len() == self.total) {
            (Some(row), true) => Paged::Whole(row, core::mem::take(&mut self.got)),
            _ => self.end(),
        }
    }

    fn end(&mut self) -> Paged {
        self.fetching = None;
        self.got.clear();
        Paged::Ended
    }
}
