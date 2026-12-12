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

//! The newest sealed list of release roots, kept in memory from each seal
//! (ops 11 and 13) until the keyring reads it for the shell to write (op 15).
//! What is kept is the sealed bytes and their generation: the machine key
//! and anything derived from it stay in sealed.rs, never here.

use spin::Mutex;

use super::seal_order::replaces;
use super::sealed::SEALED_LEN;

static LATEST: Mutex<Option<([u8; SEALED_LEN], u64)>> = Mutex::new(None);

/// What op 15 answers for the generation the caller last wrote.
pub enum Latest {
    /// Nothing sealed since: no bytes are copied.
    Unchanged,
    /// A newer list, and its generation.
    Newer([u8; SEALED_LEN], u64),
}

/// Keep `list` unless a newer one is kept already (seal_order.rs).
pub(super) fn keep(list: [u8; SEALED_LEN], generation: u64) {
    let mut latest = LATEST.lock();
    if replaces(latest.as_ref().map(|(_, g)| *g), generation) {
        *latest = Some((list, generation));
    }
}

/// The list sealed last, when its generation is not `written`.
pub fn latest_since(written: u64) -> Latest {
    match *LATEST.lock() {
        Some((list, generation)) if generation != written => Latest::Newer(list, generation),
        _ => Latest::Unchanged,
    }
}
