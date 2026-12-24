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

//! The panel the loader left lit, as the console from the handoff until the
//! boot log takes the screen: a MacBook has no UART in reach, so a refusal
//! or a fatal trap before then is drawn here, under the loader lines
//! (`cursor_y`). Pixels go through `ram_span`, MMU off or on, each row
//! cleaned to the point of coherency for the display; full, its older half
//! moves up and the loader lines stay.

use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use super::panel_draw::{line, scroll, translated};
use crate::boot::handoff::{pixel_format, FramebufferInfo};
use crate::kernel_core::init::framebuffer;
use crate::sys::boot_log::get_char_bitmap;

use super::panel_draw::{CELL_H, CELL_W};

pub(super) static BASE: AtomicU64 = AtomicU64::new(0);
static WIDTH: AtomicU32 = AtomicU32::new(0);
static HEIGHT: AtomicU32 = AtomicU32::new(0);
static STRIDE: AtomicU32 = AtomicU32::new(0);
static WHITE: AtomicU32 = AtomicU32::new(0);
pub(super) static TOP: AtomicU32 = AtomicU32::new(0);
pub(super) static ROW: AtomicU32 = AtomicU32::new(0);
pub(super) static COL: AtomicU32 = AtomicU32::new(0);
static BUSY: AtomicBool = AtomicBool::new(false);

/// At kernel entry, before the tree is read: the framebuffer the loader
/// handoff at `phys` names, when one is there (magic, version and size
/// whole), read with the MMU off, so the first line the kernel says shows.
pub(crate) fn start_early(phys: u64) {
    use crate::boot::handoff::{BootHandoffV1, HANDOFF_MAGIC, HANDOFF_VERSION};
    if phys == 0 || !phys.is_multiple_of(8) {
        return;
    }
    let Some(at) = crate::arch::aarch64::mmu::pointer::ram::<BootHandoffV1>(phys) else {
        return;
    };
    // SAFETY: entry runs with the MMU off, so `at` is `phys`; x1 is the
    // handoff the loader placed in RAM it keeps, cleaned to the point of
    // coherency before the jump.
    let h = unsafe { core::ptr::read_volatile(at) };
    let size = core::mem::size_of::<BootHandoffV1>();
    if h.magic == HANDOFF_MAGIC && h.version == HANDOFF_VERSION && usize::from(h.size) == size {
        start(&h.fb);
    }
}

/// Draw from here on, on the framebuffer `fb` names; nothing when it names
/// none or a format with no 32-bit pixel, or once already drawing.
pub(crate) fn start(fb: &FramebufferInfo) {
    if BASE.load(Ordering::Acquire) != 0 {
        return;
    }
    let white = match fb.pixel_format {
        pixel_format::XRGB2101010 => 0x3fff_ffff,
        pixel_format::BGRX | pixel_format::RGBX => 0x00ff_ffff,
        _ => return,
    };
    if !fb.is_valid() || fb.width < CELL_W || fb.height < 2 * CELL_H {
        return;
    }
    let top = fb.cursor_y.saturating_add(CELL_H / 2).min(fb.height - CELL_H);
    WIDTH.store(fb.width, Ordering::Relaxed);
    HEIGHT.store(fb.height, Ordering::Relaxed);
    STRIDE.store(fb.stride, Ordering::Relaxed);
    WHITE.store(white, Ordering::Relaxed);
    TOP.store(top, Ordering::Relaxed);
    ROW.store(top, Ordering::Relaxed);
    BASE.store(fb.ptr, Ordering::Release);
}

/// One byte of console output, drawn while the boot log is not yet on the
/// screen and no display driver has the framebuffer; a byte another CPU is
/// drawing over is dropped, never waited on.
pub(crate) fn write_byte(ch: u8) {
    let base = BASE.load(Ordering::Acquire);
    // With the MMU off every access is Device memory, where an Apple core
    // refuses an atomic swap; only the boot CPU runs then, so none is taken.
    let shared = translated();
    if base == 0
        || crate::sys::boot_log::has_screen()
        || framebuffer::taken()
        || shared && BUSY.swap(true, Ordering::Acquire)
    {
        return;
    }
    let (width, height) = (WIDTH.load(Ordering::Relaxed), HEIGHT.load(Ordering::Relaxed));
    let at = (u64::from(STRIDE.load(Ordering::Relaxed)), WHITE.load(Ordering::Relaxed));
    let (mut row, mut col) = (ROW.load(Ordering::Relaxed), COL.load(Ordering::Relaxed));
    match ch {
        b'\r' => {}
        b'\n' => (row, col) = (row + CELL_H, 0),
        _ => {
            if col + CELL_W > width {
                (row, col) = (row + CELL_H, 0);
            }
            if row + CELL_H > height {
                row = scroll(base, at.0, width, (TOP.load(Ordering::Relaxed), height), row);
            }
            if col == 0 {
                line(base, at, row, (0, width), &[0; 16]);
            }
            line(base, at, row, (col, col + CELL_W), &get_char_bitmap(ch));
            col += CELL_W;
        }
    }
    ROW.store(row, Ordering::Relaxed);
    COL.store(col, Ordering::Relaxed);
    if shared {
        BUSY.store(false, Ordering::Release);
    }
}
