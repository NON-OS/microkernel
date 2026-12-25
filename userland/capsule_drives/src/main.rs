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

//! The drive service capsule: the plugged-in USB stick, watched, shown to
//! Files and ejected (nonos_drives), over the kernel's calls for the stick.

#![no_std]
#![no_main]

extern crate alloc;

mod kernel_stick;
mod runner;

use nonos_libc::{heap_init_sized, mk_exit};

/// A directory of a stick, the sectors `look` reads and two messages.
const HEAP: usize = 4 << 20;

/// # Safety
/// The kernel enters here once, on the fresh stack of the capsule.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init_sized(HEAP).is_err() {
        mk_exit(1);
    }
    runner::run();
}
