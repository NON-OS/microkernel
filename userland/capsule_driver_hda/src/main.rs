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

//! The HD Audio driver capsule: find the controllers, bring up the first
//! that can play, then serve the audio server for as long as the capsule
//! runs.

#![no_std]
#![no_main]

extern crate alloc;

mod audio;
mod clock;
mod constants;
mod controller;
mod discover;
mod error;
mod handles;
mod protocol;
mod regs;
mod server;
mod setup;
mod start;

use nonos_libc::{heap_init, mk_exit};

/// The capsule's entry point: the heap, then the driver, which never returns.
///
/// # Safety
///
/// Only the kernel's capsule loader enters here, once, as the first code the
/// process runs: with the image's segments mapped, its relative relocations
/// and RELRO applied (`load_elf_entry_into`), and on a fresh user stack
/// aligned for the SysV entry ABI (`allocate_user_stack`). It must never be
/// called from Rust.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        mk_exit(1);
    }
    start::start()
}
