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

//! The reviews of the market: those from other machines, those written
//! here, and the review key, each read back once vfs has loaded its store.

use nonos_app_skeleton::clients::vfs;
use nonos_ed25519::KeyPair;

use super::book::Book;
use super::files::{MINE, PEERS};
use super::keep::restore;
use super::key::{make, read, Key};
use super::mine::{Mine, Writer};
use super::pool::Pool;
use super::writer::receipt_key;

#[derive(Default)]
pub struct Reviews {
    pub book: Book,
    pub mine: Mine,
    key: Option<Key>,
}

impl Reviews {
    /// Read back what is not read yet; a part that cannot be read yet is
    /// asked for again on the next request.
    pub fn restore(&mut self) {
        if (self.book.loaded() && self.mine.loaded() && self.key.is_some())
            || vfs::store_settled() != Ok(true)
        {
            return;
        }
        if !self.book.loaded() {
            restore(&mut self.book, &PEERS);
        }
        // The key first: the reviews kept as written here are checked by it.
        if self.key.is_none() {
            self.key = read();
            self.own();
        }
        if !self.mine.loaded() && self.key.is_some() {
            restore(&mut self.mine, &MINE);
        }
    }

    /// Tell the reviews kept here which machine they must be by.
    fn own(&mut self) {
        if let Some(Key::Held(kp)) = &self.key {
            let writer = Writer { key: kp.public, receipts: receipt_key(&kp.private) };
            self.mine.set_writer(writer);
        }
    }

    /// The review key, made with the first review; None before the kept
    /// one is read, or when none could be made.
    pub fn key(&mut self) -> Option<&KeyPair> {
        if matches!(self.key, Some(Key::Absent)) {
            self.key = make().map(Key::Held).or(Some(Key::Absent));
            self.own();
        }
        match &self.key {
            Some(Key::Held(kp)) => Some(kp),
            _ => None,
        }
    }
}
