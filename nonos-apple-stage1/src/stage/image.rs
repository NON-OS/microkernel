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

//! The carried kernel bytes: the stage copy of them, and placing
//! the segments of the admitted kernel in RAM by the rules of the loader.

use super::report::{show, stop};
use super::stop::Stop;
use crate::carry_evidence::Evidence;
use crate::cpu;
use crate::fbcon::Console;
use crate::kernel_load;

/// A carried block copied into the arena: from here on only the copy is
/// read, so what is checked is what is loaded and entered.
pub(super) fn copy_in(con: &mut Option<Console>, at: u64, len: u64) -> &'static [u8] {
    let Ok(layout) = core::alloc::Layout::from_size_align(len as usize, 16) else {
        stop(con, Stop::NoArena)
    };
    // SAFETY: `layout` is not zero-sized: `carry::find` and
    // `carry_evidence::find` refuse an empty block.
    let to = unsafe { alloc::alloc::alloc(layout) };
    if to.is_null() {
        stop(con, Stop::NoArena);
    }
    // SAFETY: `find` bounded `[at, at + len)` inside what iBoot loaded and
    // it is mapped Normal; `to` is `len` fresh bytes of the arena, which
    // `heap::place` put clear of it; the copy is never freed.
    unsafe {
        core::ptr::copy_nonoverlapping(at as *const u8, to, len as usize);
        core::slice::from_raw_parts(to, len as usize)
    }
}

/// The evidence blocks copied into the arena too, so nothing past the stage
/// is read again and the kernel may be placed there. Cleaned to the point of
/// coherency: the kernel may read them before its caches are on.
pub(super) fn copy_evidence(con: &mut Option<Console>, e: &mut Evidence) {
    for (at, len) in [&mut e.trailer, &mut e.record].into_iter().flatten() {
        let copy = copy_in(con, *at, *len).as_ptr() as u64;
        cpu::clean(copy, copy + *len);
        *at = copy;
    }
}

/// Under QEMU only: overwrite the bytes iBoot loaded once they are copied,
/// so a boot that still enters proves the stage checked and loaded its copy
/// and never went back to the original.
///
/// # Safety
/// `[at, at + len)` is the carried image, mapped Normal, read by nothing.
#[cfg(feature = "semihosting")]
pub(super) unsafe fn scribble(at: u64, len: u64) {
    unsafe { core::ptr::write_bytes(at as *mut u8, 0xA5, len as usize) };
}

/// Place the admitted kernel by the rules of the loader, write its segments and
/// zero what follows their file bytes, and clean it to the point of
/// coherency. Stops when it cannot be placed. Returns the physical entry.
pub(super) fn load(
    con: &mut Option<Console>,
    kernel: &[u8],
    top: u64,
    ram_base: u64,
    ram_end: u64,
    avoid: &[(u64, u64)],
    window: Option<(u64, u64)>,
) -> u64 {
    let Ok(layout) = kernel_load::read(kernel) else { stop(con, Stop::KernelUnplaceable) };
    // Inside the execute window when one is named (an Apple core runs code
    // only there once its MMU is on), else where the loader places it.
    let inside = window.and_then(|(lo, hi)| kernel_load::place(&layout, lo, ram_base, hi, avoid));
    let placed = inside.or_else(|| kernel_load::place(&layout, top, ram_base, ram_end, avoid));
    let Some(placed) = placed else { stop(con, Stop::NoKernelRoom) };
    cpu::invalidate(placed.block, placed.end);
    for (to, from, file, zero) in kernel_load::writes(&layout, &placed) {
        // SAFETY: `read` held each segment file bytes inside `kernel` and
        // `place` put `[load, end)`, which holds every destination, inside
        // RAM and clear of everything the stage still uses; the map is on
        // and the block is RAM, mapped Normal.
        unsafe {
            core::ptr::copy_nonoverlapping(
                kernel.as_ptr().add(from as usize),
                to as *mut u8,
                file as usize,
            );
            core::ptr::write_bytes((to + file) as *mut u8, 0, zero as usize);
        }
    }
    cpu::clean(placed.block, placed.end);
    if let Some(c) = con {
        c.write(b"kernel placed at ");
        c.hex(placed.load);
        c.write(b", entry ");
        c.hex(placed.entry);
        c.write(if inside.is_some() { b", in the execute window\n" } else { b"\n" });
    }
    show(con);
    #[cfg(feature = "semihosting")]
    crate::semihosting::dump(b"stage1-kernel-placed.bin\0", &{
        let mut out = [0u8; 40];
        for (i, v) in [placed.block, placed.load, placed.entry, placed.end, super::tree::at()]
            .into_iter()
            .enumerate()
        {
            out[8 * i..8 * i + 8].copy_from_slice(&v.to_le_bytes());
        }
        out
    });
    placed.entry
}
