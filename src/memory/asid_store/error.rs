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

//! `StoreError`: why a store into an address space was refused, with
//! nothing written: overflow, unmapped or read-only page, misaligned word,
//! a write past the frame, or a bad frame.

/// Why a store into an address space was refused. Nothing of the refused
/// piece is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreError {
    /// The end of the span does not fit in an address.
    Overflow,
    /// A page of the span has no 4 KiB leaf in the address space.
    Unmapped,
    /// A page of the span is mapped without both USER and WRITE.
    NotWritable,
    /// A word store at an address that is not a multiple of its size, which
    /// is the only way a word can cross a page.
    Misaligned,
    /// A write that would run past the end of its frame.
    CrossesPage,
    /// A frame address that is not page aligned, or a frame the directmap
    /// does not reach.
    BadFrame,
}
