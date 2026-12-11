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

//! the builtins of compiler-rt for C programs on NONOS, from Rust
//! compiler_builtins in the pinned toolchain: the soft 128-bit float and
//! integer helpers clang calls (the long double printf of musl on aarch64 needs
//! __addtf3 and its kin) where the host clang ships no compiler-rt for the
//! target. The archive holds only those helpers: memcpy and its kin are the C
//! those of library, so the mem feature stays off.

#![no_std]
#![feature(rustc_private, core_intrinsics)]
#![allow(internal_features)]

extern crate compiler_builtins;

/// Nothing in the helpers panics on an input C can pass; were one to, the
/// program ends here, as the abort of C ends it.
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::intrinsics::abort()
}
