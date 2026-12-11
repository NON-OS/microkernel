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

//! `HardeningError`, the memory hardening findings: W^X, guard page, stack,
//! heap, double free, use after free and canary faults, missing guards or
//! canaries, unmapped memory and bad pointers; and `HardeningResult`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardeningError {
    NotInitialized,
    WXViolation,
    GuardPageViolation,
    StackOverflow,
    HeapCorruption,
    DoubleFree,
    UseAfterFree,
    CanaryCorrupted,
    GuardPageNotFound,
    CanaryNotFound,
    MemoryNotMapped,
    InvalidPointer,
}

pub type HardeningResult<T> = Result<T, HardeningError>;
