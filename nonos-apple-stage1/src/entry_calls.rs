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

//! The Rust the entry code calls: the relocation before any other Rust,
//! then the booting core run of the stage.

use crate::{relocate, stage};

/// The call of the entry code, before any other Rust: write every relocation.
/// 0, or the `Refused` value the entry code parks on.
///
/// # Safety
/// The booting core, MMU off, before anything reads the data of the image; the
/// arguments are the linker symbols as the entry code found them.
#[no_mangle]
unsafe extern "C" fn stage1_relocate(
    start: *const relocate::Rela,
    end: *const relocate::Rela,
    base: u64,
    len: u64,
) -> u64 {
    let count = (end as usize - start as usize) / core::mem::size_of::<relocate::Rela>();
    // SAFETY: the linker put `count` entries between the two symbols.
    let relas = unsafe { core::slice::from_raw_parts(start, count) };
    if let Err(refused) = relocate::check(relas, base, len) {
        return refused as u64;
    }
    for r in relas {
        let place = (base + r.offset) as *mut u64;
        // SAFETY: `check` proved the place inside the loaded image and
        // aligned; nothing reads the data of the image yet.
        unsafe { core::ptr::write_volatile(place, relocate::value(r, base)) };
    }
    0
}

/// The booting core, relocated, on its stack, with `.bss` cleared. It
/// copies `.data` aside before any static is written (stage::measure).
#[no_mangle]
extern "C" fn stage1_main(boot_args: u64, base: u64) -> ! {
    stage::measure::snapshot();
    stage::run(boot_args, base)
}
