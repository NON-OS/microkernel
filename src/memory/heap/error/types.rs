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

//! `HeapError`, the failures of the kernel heap from init state and exhaustion
//! to map faults, corruption, double frees and bad pointers; its
//! `HeapResult` alias, `Display`, and map from message strings.

use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeapError {
    NotInitialized,
    AlreadyInitialized,
    OutOfMemory,
    AllocationTooLarge,
    InvalidLayout,
    FrameAllocationFailed,
    MappingFailed,
    DoubleFree,
    HeapCorruption,
    BufferOverflow,
    InvalidPointer,
    PointerOutOfRange,
    SizeMismatch,
    IntegrityCheckFailed,
}

pub type HeapResult<T> = Result<T, HeapError>;

impl fmt::Display for HeapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl From<&'static str> for HeapError {
    fn from(s: &'static str) -> Self {
        match s {
            "Failed to allocate heap frames" => Self::FrameAllocationFailed,
            "Failed to map heap page" => Self::MappingFailed,
            _ => Self::OutOfMemory,
        }
    }
}
