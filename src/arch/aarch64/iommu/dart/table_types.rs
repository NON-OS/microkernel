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

//! What a DART address space (table.rs) is built from and gives back.

/// Memory for tables: physical addresses of 16 KiB, zeroed, page aligned.
pub trait Tables {
    fn alloc(&mut self) -> Option<u64>;
    fn read(&self, table: u64, index: usize) -> u64;
    fn write(&mut self, table: u64, index: usize, entry: u64);
    /// Take back a table `alloc` gave, once no walk can reach it.
    fn free(&mut self, table: u64);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapError {
    /// A device or physical address off a 16 KiB page.
    Unaligned,
    /// A device address past what the tables reach.
    OutOfRange,
    /// A physical address no entry can hold, or an access of neither read
    /// nor write.
    Unmappable,
    /// The page is mapped already: a mapping is never replaced in place.
    Mapped,
    /// No memory for a table.
    NoMemory,
}

/// A page unmapped from the tables that the TLB of a stream may still reach: it
/// is not to be freed or reused until `Dart::retire` has flushed it.
#[must_use = "an unmapped page stays reachable until its streams are flushed"]
#[derive(Debug, PartialEq, Eq)]
pub struct Stale {
    pub iova: u64,
    pub(super) pa: u64,
    /// The root of the space it was unmapped from: every stream attached to
    /// that root is flushed before the page comes back.
    pub(super) root: u64,
}
