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

//! QuickJS-ng embedded as a no_std JavaScript engine. The C core is compiled
//! freestanding by build.rs; this crate supplies the C-ABI symbols it links
//! against from the Rust allocator and the libm crate.

#![no_std]

extern crate alloc;

// The hosted harness build links the system libc, which provides everything
// the freestanding stub layers exist to supply.
#[cfg(not(feature = "hosted"))]
mod alloc_stubs;
mod engine;
#[cfg(not(feature = "hosted"))]
mod math_stubs;
#[cfg(not(feature = "hosted"))]
mod misc_stubs;
pub mod pool;
#[cfg(not(feature = "hosted"))]
mod str_stubs;

pub use engine::{
    Asked, Dialog, Engine, Key, Limits, Press, Stop, MOD_ALT, MOD_CTRL, MOD_META, MOD_SHIFT,
};
