// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

use super::state::{convert_color, is_initialized, FB_HEIGHT, FB_PTR, FB_STRIDE, FB_WIDTH};
use core::sync::atomic::Ordering;

/// Write `px` to row `y` from `x`, as far as the row goes.
pub fn put_row(x: u32, y: u32, px: &[u32]) {
    if !is_initialized() {
        return;
    }
    let (w, h, s) = (
        FB_WIDTH.load(Ordering::Relaxed),
        FB_HEIGHT.load(Ordering::Relaxed),
        FB_STRIDE.load(Ordering::Relaxed),
    );
    if x >= w || y >= h {
        return;
    }
    let fb = FB_PTR.load(Ordering::Relaxed) as *mut u32;
    let at = y as usize * s as usize + x as usize;
    for (i, &c) in px.iter().take((w - x) as usize).enumerate() {
        // SAFETY: FB_PTR is the GOP frame buffer, set with FB_WIDTH, FB_HEIGHT and
        // FB_STRIDE when it was initialized (is_initialized); the row is inside the
        // visible rectangle, checked above, the pixels stop at its width, and the
        // stride is at least the width (GOP PixelsPerScanLine), so each 32-bit pixel
        // lies in the buffer.
        unsafe {
            fb.add(at + i).write_volatile(convert_color(c));
        }
    }
}
