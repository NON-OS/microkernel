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

//! The measurement the stage takes of itself, for the kernel to hold to the
//! boot root (nonos_boot_measure::apple_stage): the image from its first
//! byte to `__load_end`, every relocated slot read as zero.
//!
//! The stage writes its own `.data` once it runs, so `.data` is copied at
//! the top of `stage1_main`, before any Rust code writes a static, with
//! aligned word reads: the MMU is off and every access is Device memory.
//! The hash itself waits for the caches (`measure`). The image before
//! `.data` is only ever written at its relocated slots.

use alloc::vec::Vec;
use core::ptr::{addr_of, addr_of_mut};

use nonos_boot_measure::apple_stage::apple_stage1;

extern "C" {
    static __rela_start: u8;
    static __rela_end: u8;
    static __load_end: u8;
}

/// The most `.data` copied; a longer one leaves the stage unmeasured.
const TAIL_WORDS: usize = 1024;

static mut TAIL: [u64; TAIL_WORDS] = [0; TAIL_WORDS];
/// The bytes of `.data` copied, plus one; zero while none are.
static mut TAKEN: usize = 0;
static mut MEASURED: [u8; 32] = [0; 32];

fn bounds() -> (usize, usize, usize) {
    // Linker symbols: only their addresses are taken.
    (addr_of!(__rela_start) as usize, addr_of!(__rela_end) as usize, addr_of!(__load_end) as usize)
}

/// Copy `.data` aside. The booting core alone runs this, first thing in
/// `stage1_main`.
pub fn snapshot() {
    let (_, from, to) = bounds();
    if from % 8 != 0 || to < from || to - from > TAIL_WORDS * 8 {
        return;
    }
    for i in 0..(to - from).div_ceil(8) {
        // SAFETY: an aligned word of the image as iBoot loaded it; the
        // last may run into `.bss`, which the image holds, and only the
        // bytes before `__load_end` are kept. TAIL is written by this core
        // alone, before anything reads it.
        unsafe {
            let w = core::ptr::read_volatile((from + i * 8) as *const u64);
            core::ptr::write_volatile(addr_of_mut!(TAIL[i]), w);
        }
    }
    // SAFETY: as TAIL.
    unsafe { core::ptr::write_volatile(addr_of_mut!(TAKEN), to - from + 1) };
}

/// The measurement, once the caches are on and the arena is up: None when
/// `.data` was not copied or the relocation table is refused.
pub fn measure(base: u64) -> Option<&'static [u8; 32]> {
    let (start, end, _) = bounds();
    // SAFETY: written once by `snapshot`, read only here.
    let taken = unsafe { *addr_of!(TAKEN) }.checked_sub(1)?;
    let base = base as usize;
    let rela = (start.checked_sub(base)?, end.checked_sub(base)?);
    let mut image = Vec::new();
    image.try_reserve_exact(rela.1 + taken).ok()?;
    // SAFETY: `[base, __rela_end)` is the image, mapped Normal; TAIL holds
    // at least `taken` bytes `snapshot` wrote.
    unsafe {
        image.extend_from_slice(core::slice::from_raw_parts(base as *const u8, rela.1));
        let tail = addr_of!(TAIL) as *const u8;
        image.extend_from_slice(core::slice::from_raw_parts(tail, taken));
    }
    let m = apple_stage1(&image, rela).ok()?;
    #[cfg(feature = "semihosting")]
    crate::semihosting::dump(b"stage1-measurement.bin\0", &m);
    // SAFETY: the booting core alone writes MEASURED, once; the handoff
    // names it and the stage keeps it.
    unsafe {
        *addr_of_mut!(MEASURED) = m;
        Some(&*addr_of!(MEASURED))
    }
}
