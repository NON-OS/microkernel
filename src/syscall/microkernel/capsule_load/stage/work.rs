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

//! What a worker on an entry of the books asks for and is answered
//! (`books_work.rs`): the entry it may take, the unit it owns while it zeroes
//! with the lock let go, and the answer of each hold.

use super::super::stage_bounds::STAGE_ENTRIES;
use super::account::Token;
use super::entry::Release;

/// Frames zeroed between two yields: one `SERVE_UNIT` of 64 KiB.
pub(crate) const UNIT_PAGES: usize = 16;

/// Which entry a worker may take.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Pick {
    /// Any `Dying` entry: the drain.
    AnyDying,
    /// A `Dying` entry of the account of this token: a call that pays for
    /// the zeroing of its own dying runs before it stages again.
    DyingOf(Token),
    /// The `Live` entry in this slot with this serial: `finish`.
    Mine(Slot, u64),
}

/// One unit of zeroing, done by its owner with the lock let go.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Unit {
    pub(crate) slot: Slot,
    pub(crate) serial: u64,
    pub(crate) start: u64,
    pub(crate) from: usize,
    pub(crate) pages: usize,
}

pub(crate) enum Begin {
    Nothing,
    Unit(Unit),
    Free(Release),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum End {
    Refused,
    More,
    Free(Release),
}

/// The index of an entry in the books, below `STAGE_ENTRIES`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Slot(usize);

impl Slot {
    pub(crate) fn of(i: usize) -> Option<Slot> {
        (i < STAGE_ENTRIES).then_some(Slot(i))
    }

    pub(crate) const fn get(self) -> usize {
        self.0
    }
}
