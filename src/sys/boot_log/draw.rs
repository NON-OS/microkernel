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

//! Boot log framebuffer drawing: `put_pixel` with bounds checks,
//! `fill_rect`, and the font scale chosen for large panels.

use super::font::get_char_bitmap;
use crate::kernel_core::init::framebuffer::KernelFramebuffer;

pub(super) fn put_pixel(fb: &KernelFramebuffer, x: u32, y: u32, native: u32) {
    if x >= fb.width || y >= fb.height {
        return;
    }
    let off = (y as usize) * (fb.stride as usize) + (x as usize) * 4;
    let addr = fb.base_va.as_u64() + fb.offset as u64 + off as u64;
    // SAFETY: a KernelFramebuffer is built only over a mapped frame (the
    // framebuffer init MMIO window, or the early screen checked identity
    // frame), stride * height bytes from base_va + offset; (x, y) lies inside
    // width and height (checked above), so the aligned u32 is in it.
    unsafe { core::ptr::write_volatile(addr as *mut u32, native) }
}

pub(crate) fn fill_rect(fb: &KernelFramebuffer, x: u32, y: u32, w: u32, h: u32, color: u32) {
    let native = fb.packing.pack(color);
    for dy in 0..h {
        for dx in 0..w {
            put_pixel(fb, x + dx, y + dy, native);
        }
    }
}

/// Framebuffer pixels per font pixel, each way: two on a panel of 2560 by
/// 1440 or more, where an 8 by 16 glyph is too small to read, as the
/// compositor and the desktop shell scale theirs. Every advance and line
/// height on these screens is a multiple of it.
// The console font pixels per framebuffer pixel: the compositor HiDPI
// rule, so the boot log, the panic screen and the desktop agree, and a
// panel whose EDID gives its size is judged by its density, not its mode.
pub(crate) fn scale(fb: &KernelFramebuffer) -> u32 {
    fb.hidpi_scale()
}

pub(super) fn draw_char(fb: &KernelFramebuffer, x: u32, y: u32, ch: u8, color: u32) {
    let native = fb.packing.pack(color);
    let glyph = get_char_bitmap(ch);
    let s = scale(fb);
    for (row, &bits) in glyph.iter().enumerate() {
        for col in 0..8u32 {
            if (bits >> (7 - col)) & 1 == 1 {
                for dy in 0..s {
                    for dx in 0..s {
                        put_pixel(fb, x + col * s + dx, y + row as u32 * s + dy, native);
                    }
                }
            }
        }
    }
}

/// Move the rows from `top + by` to the bottom up by `by`, and clear the
/// `by` rows that leaves at the bottom; rows above `top` are kept.
pub(super) fn scroll_up(fb: &KernelFramebuffer, top: u32, by: u32) {
    let (stride, width, height) = (fb.stride as usize, fb.width as usize, fb.height as usize);
    let row = |y: usize| fb.base_va.as_u64() as usize + fb.offset + y * stride;
    for y in top as usize..height {
        let from = y + by as usize;
        for x in 0..width {
            // SAFETY: rows y and from lie below height and pixel x below
            // width, so each aligned u32 is inside the stride * height
            // bytes the KernelFramebuffer maps.
            unsafe {
                let v = if from < height {
                    core::ptr::read_volatile((row(from) as *const u32).add(x))
                } else {
                    0
                };
                core::ptr::write_volatile((row(y) as *mut u32).add(x), v);
            }
        }
    }
}
