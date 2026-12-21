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
//! `compiler_builtins` in the pinned toolchain: the soft 128-bit float and
//! integer helpers clang calls (the long double printf of musl on aarch64 needs
//! `__addtf3` and its kin) where the host clang ships no compiler-rt for the
//! target, and `__clear_cache` and the complex multiply and divide
//! (`complex.rs`), which `compiler_builtins` leaves to compiler-rt.
//! The archive holds only those helpers: memcpy and its kin are the C
//! those of library, so the mem feature stays off.

#![cfg_attr(not(test), no_std)]
#![feature(f128)]
#![cfg_attr(not(test), feature(rustc_private))]

#[cfg(not(test))]
extern crate compiler_builtins;

mod complex;
mod complex_parts;
#[cfg(test)]
mod complex_tests;

/// compiler-rt instruction-cache synchronisation after code is written
/// (libffi calls it for a closure trampoline). A NONOS process never
/// writes memory it can execute: `MkMmap` refuses a mapping both writable and
/// executable, and no call turns a written page executable, so every byte
/// it runs was placed by the kernel, which synchronised the caches as it
/// mapped it. There is never a written range to synchronise, so this has
/// nothing to do, and EL0 could not do it in any case: the kernel leaves
/// `SCTLR_EL1.UCI` clear, so cache maintenance from user mode traps.
#[cfg(target_arch = "aarch64")]
#[unsafe(no_mangle)]
pub extern "C" fn __clear_cache(_start: *mut u8, _end: *mut u8) {}

#[cfg(not(test))]
unsafe extern "C" {
    /// The abort of the C library, which the program links beside this archive.
    fn abort() -> !;
}

/// Nothing in the helpers panics on an input C can pass; were one to, the
/// program ends as the abort of C ends it.
#[cfg(not(test))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    // SAFETY: abort takes nothing and never returns; every program this
    // archive is linked into links the C library, which defines it.
    unsafe { abort() }
}
