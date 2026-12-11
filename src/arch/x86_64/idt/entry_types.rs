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

//! Handler pointer types for IDT gates: `IsrEntry` for assembly stubs, and
//! `ExceptionHandler` and `ExceptionHandlerWithError` for Rust handlers.

/// An interrupt entry stub: assembly the CPU jumps to through a gate. The
/// gate holds its address. A fn item names no address until it is coerced
/// to this pointer type, so gates take the pointer and never a generic.
pub type IsrEntry = unsafe extern "C" fn();

pub type ExceptionHandler = extern "C" fn(&mut super::entry_frame::InterruptFrame);
pub type ExceptionHandlerWithError = extern "C" fn(&mut super::entry_frame::InterruptFrame, u64);
