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

//! A join's passphrase on its way to the driver, in a buffer wiped when it
//! is dropped, whichever thread drops it and however the join went. The
//! bytes live in one heap buffer that never moves: the request that
//! carries a `Secret` from the panel to the worker moves only its pointer,
//! so the passphrase is held in that one place until it is wiped.

use alloc::boxed::Box;

use super::super::cache::STRING_CAP;
use super::wipe;

/// A passphrase on its way to the driver, wiped when dropped.
pub(super) struct Secret {
    bytes: Box<[u8; STRING_CAP]>,
    len: usize,
}

impl Secret {
    pub(super) fn new(from: &[u8]) -> Self {
        // Zeroes go onto the heap first; the passphrase is copied in there.
        let mut bytes = Box::new([0u8; STRING_CAP]);
        let len = from.len().min(STRING_CAP);
        bytes[..len].copy_from_slice(&from[..len]);
        Self { bytes, len }
    }

    pub(super) fn as_slice(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        wipe(&mut self.bytes[..]);
        self.len = 0;
    }
}
