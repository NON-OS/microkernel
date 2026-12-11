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

//! `MmioError`, the MMIO failure cases (init, size, alignment, exhausted
//! window, unknown region, bounds, map and unmap, overflow, misaligned
//! access), and `MmioResult`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmioError {
    NotInitialized,
    InvalidSize,
    NotPageAligned,
    AddressSpaceExhausted,
    RegionNotFound,
    AccessOutOfBounds,
    InvalidBaseAddress,
    MappingFailed,
    UnmapFailed,
    Overflow,
    Misaligned,
}

pub type MmioResult<T> = Result<T, MmioError>;
