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

//! Bytes that passed their check (adr/0024), pure, so `kernel_proofs`
//! holds it. Only `Checked::of` makes one, so the cache of the shelf holds
//! nothing else, and the bytes it holds are the buffer that was hashed.

use alloc::vec::Vec;

/// A chunk whose check passed.
pub(crate) struct Checked {
    bytes: Vec<u8>,
}

impl Checked {
    /// `bytes` when `check` passes on them, the same buffer; the caller
    /// runs it before it takes the lock of the shelf.
    pub(crate) fn of(bytes: Vec<u8>, check: impl FnOnce(&[u8]) -> bool) -> Option<Checked> {
        check(&bytes).then_some(Checked { bytes })
    }

    /// The buffer that was checked, moved out.
    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}
