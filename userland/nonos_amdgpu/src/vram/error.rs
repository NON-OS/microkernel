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

use super::owner::Owner;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VramError {
    /// A range or request of no bytes.
    ZeroSize,
    /// A base, range size or request size that is not a whole number of
    /// pages.
    Misaligned { value: u64 },
    /// An alignment that is not a power of two.
    BadAlignment { align: u64 },
    /// The end of the range does not fit 64 bits.
    RangeOverflow,
    /// No gap holds the request at its alignment.
    OutOfMemory { size: u64 },
    /// Every slot of the allocation table is in use.
    TableFull,
    /// The allocation is held by another owner.
    WrongOwner { owner: Owner, holder: Owner },
    /// The allocation was issued and has already been freed.
    DoubleFree { id: u64 },
    /// No allocation was ever issued under this id.
    UnknownHandle { id: u64 },
    /// The region could not be cleared; it stays held so it is never
    /// handed to anyone uncleared.
    ClearFailed { offset: u64, size: u64 },
}
