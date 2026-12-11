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

//! What a pool of reviews offers its file (keep.rs): both the reviews from
//! other machines (book.rs) and those written here (mine.rs) are one.

use alloc::vec::Vec;

use super::book::NotPut;

pub trait Pool {
    /// Whether the file of earlier boots is in the pool, so that writing the
    /// pool whole keeps them.
    fn loaded(&self) -> bool;
    /// The records of the file put back ahead of those taken this boot,
    /// each read and checked again; what each refused one was refused for.
    fn reload(&mut self, records: &[&[u8]]) -> Vec<NotPut>;
    /// Every record, in the order the file keeps them.
    fn records(&self) -> Vec<&[u8]>;
}

impl Pool for super::book::Book {
    fn loaded(&self) -> bool {
        super::book::Book::loaded(self)
    }

    fn reload(&mut self, records: &[&[u8]]) -> Vec<NotPut> {
        super::book::Book::reload(self, records)
    }

    fn records(&self) -> Vec<&[u8]> {
        super::book::Book::records(self)
    }
}
