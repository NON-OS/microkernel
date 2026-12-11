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

//! Drawing for the early panel console (panel.rs): one text cell row at a
//! time, at twice the 8 by 16 font, through `ram_span` so the pixels land
//! with the MMU off or on, cleaned to the point of coherency.

pub(super) const SCALE: u32 = 2;
pub(super) const CELL_W: u32 = 8 * SCALE;
pub(super) const CELL_H: u32 = 16 * SCALE;

/// Draw cell rows `[row, row + CELL_H)` across pixels `[from, to)` of the
/// framebuffer at `base` (`at`: its stride and white): the glyph `bits` in
/// its first cell, or blank where `bits` is all zero.
pub(super) fn line(base: u64, at: (u64, u32), row: u32, (from, to): (u32, u32), bits: &[u8; 16]) {
    let (stride, white) = at;
    let len = u64::from(to - from) * 4;
    for y in 0..CELL_H {
        let pa = base + u64::from(row + y) * stride + u64::from(from) * 4;
        let Some(px) = crate::arch::aarch64::mmu::pointer::ram_span(pa, len) else {
            return;
        };
        let bits = bits[(y / SCALE) as usize];
        for x in 0..(to - from) {
            let on = x < CELL_W && bits & (0x80 >> (x / SCALE)) != 0;
            // SAFETY: `ram_span` reached these `len` bytes of the framebuffer
            // the loader handed over, RAM kept for it.
            unsafe {
                core::ptr::write_volatile(
                    px.cast::<u32>().add(x as usize),
                    if on { white } else { 0 },
                )
            };
        }
        clean(px as u64, len);
    }
}

/// Full at `row`: move the rows under the loader lines (`span`: top and
/// height) up by whole cells, about half of them, clear what that frees at
/// the foot, and return the row to draw next. Rows go through `ram_span`, so
/// this works with the MMU off or on, and each is cleaned for the display.
pub(super) fn scroll(base: u64, stride: u64, width: u32, span: (u32, u32), row: u32) -> u32 {
    let (top, height) = span;
    if row <= top {
        return top;
    }
    let by = ((height - top) / 2 / CELL_H * CELL_H).max(CELL_H).min(row - top);
    let len = u64::from(width) * 4;
    for y in top..height {
        let (to, from) = (base + u64::from(y) * stride, base + u64::from(y + by) * stride);
        let Some(dst) = crate::arch::aarch64::mmu::pointer::ram_span(to, len) else {
            return top;
        };
        let src =
            (y + by < height).then(|| crate::arch::aarch64::mmu::pointer::ram_span(from, len));
        for x in 0..width as usize {
            // SAFETY: `ram_span` reached both rows, `len` bytes each, of the
            // framebuffer the loader handed over; each u32 is one pixel.
            unsafe {
                let v = match src {
                    Some(Some(p)) => core::ptr::read_volatile(p.cast::<u32>().add(x)),
                    _ => 0,
                };
                core::ptr::write_volatile(dst.cast::<u32>().add(x), v);
            }
        }
        clean(dst as u64, len);
    }
    row - by
}

fn clean(at: u64, len: u64) {
    let mut line = at & !63;
    while line < at + len {
        // SAFETY: cleaning a line of the framebuffer changes no memory.
        unsafe {
            core::arch::asm!("dc civac, {}", in(reg) line, options(nostack, preserves_flags))
        };
        line += 64;
    }
    // SAFETY: a data barrier so the cleaned lines reach memory before the
    // next one is drawn; it changes no memory and no register.
    unsafe { core::arch::asm!("dsb sy", options(nostack, preserves_flags)) };
}

/// Whether stage 1 translation is on for this CPU (SCTLR_EL1.M).
pub(super) fn translated() -> bool {
    let sctlr: u64;
    // SAFETY: reading SCTLR_EL1 at EL1 has no effect.
    unsafe {
        core::arch::asm!("mrs {}, sctlr_el1", out(reg) sctlr, options(nomem, nostack, preserves_flags))
    };
    sctlr & 1 != 0
}
