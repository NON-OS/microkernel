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

//! The rows a paint may change. A caller that repaints a band of rows only
//! (the desktop shell, when a part of its frame changed) names them here,
//! and every primitive that writes pixels leaves the other rows as they
//! were: the rectangles, the blends, the clear, the image blit and both
//! fonts. The rows are a buffer's own, counted from its top; a buffer cut
//! from another (`PaintBuffer::sub`) counts from its own top, so a caller
//! naming rows draws on the buffer they are rows of. Every row until named,
//! and again once `every_row` is called.

use core::sync::atomic::{AtomicU32, Ordering};

static TOP: AtomicU32 = AtomicU32::new(0);
static BOTTOM: AtomicU32 = AtomicU32::new(u32::MAX);

/// Only rows `top..bottom` change from now on; none when `top >= bottom`.
pub fn set_rows(top: u32, bottom: u32) {
    TOP.store(top, Ordering::Relaxed);
    BOTTOM.store(bottom, Ordering::Relaxed);
}

/// Every row changes again.
pub fn every_row() {
    set_rows(0, u32::MAX);
}

/// The rows that may change, `top..bottom`.
pub fn rows() -> (u32, u32) {
    (TOP.load(Ordering::Relaxed), BOTTOM.load(Ordering::Relaxed))
}

/// Rows `y0..y1` cut to the rows that may change, empty when none is.
pub fn cut(y0: u32, y1: u32) -> (u32, u32) {
    let (top, bottom) = rows();
    let (a, b) = (y0.max(top), y1.min(bottom));
    (a, b.max(a))
}

/// Whether row `y` may change.
pub fn keeps(y: u32) -> bool {
    let (top, bottom) = rows();
    y >= top && y < bottom
}
