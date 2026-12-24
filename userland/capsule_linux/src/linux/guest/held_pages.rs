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

//! The pages a guest holds of its box's memory ceiling (boxed/memory.rs),
//! given back when the guest goes, however it goes: its exit, a fork the
//! family never adopts, or a start that failed.

/// Bytes of the ceiling a guest holds; they go back when it is dropped.
#[derive(Default)]
pub struct HeldPages(u64);

impl HeldPages {
    /// For a fork's child: the copy of its parent's pages, already taken
    /// from the ceiling for it.
    pub fn taken(bytes: u64) -> Self {
        HeldPages(bytes)
    }

    pub fn bytes(&self) -> u64 {
        self.0
    }

    /// Bytes just taken from the ceiling and mapped.
    pub fn add(&mut self, bytes: u64) {
        self.0 = self.0.saturating_add(bytes);
    }

    /// Bytes unmapped, given back to the ceiling.
    pub fn give(&mut self, bytes: u64) {
        let bytes = bytes.min(self.0);
        self.0 -= bytes;
        crate::linux::boxed::give_pages(bytes);
    }

    /// Every byte, as an exec empties the address space.
    pub fn give_all(&mut self) {
        self.give(self.0);
    }
}

impl Drop for HeldPages {
    fn drop(&mut self) {
        self.give_all();
    }
}
