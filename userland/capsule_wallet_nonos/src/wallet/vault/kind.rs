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
//! The byte that says how the wallet came, read and written in one place.

use crate::wallet::event::locking::keep_plan::Came;

/// What the record says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Record {
    Says(Came),
    /// No record: a machine without a wallet, or a wallet older than it.
    Absent,
    /// A byte that is no answer. The wallet beside it is kept and used: only
    /// one known to be unfinished may be offered for removal.
    Unclear,
    /// The store did not answer: ask again.
    Silent,
}

pub fn byte(came: Came) -> u8 {
    match came {
        Came::Words => 0,
        Came::Key => 1,
        Came::Unfinished => 2,
    }
}

pub fn read(b: u8) -> Record {
    match b {
        0 => Record::Says(Came::Words),
        1 => Record::Says(Came::Key),
        2 => Record::Says(Came::Unfinished),
        _ => Record::Unclear,
    }
}
