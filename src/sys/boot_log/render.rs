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

//! `write_line`: draws a tagged boot log line on the framebuffer at the
//! current row, scaled for the panel, moving the older half up when the
//! screen fills.

use super::draw::{draw_char, fill_rect, scale, scroll_up};
use super::state::{BAND_PITCH, LOG_Y, MIN_LOG_Y};
use crate::kernel_core::init::framebuffer::{drawable, KernelFramebuffer};
use core::sync::atomic::Ordering;

const LINE_H: u32 = 18;
const MSG_COLOR: u32 = 0x00C8D0D8;
/// The one tag still drawn once the desktop has the panel (owner.rs).
pub(super) const FATAL: &str = "FATAL";

pub(super) fn write_line(tag: &str, msg: &str, color: u32) {
    // Only once the log has taken the panel (init::take_screen): before, its
    // rows are not set, and the panel console of a NONOS loader draws the
    // line from serial in its place.
    let shown = if tag == FATAL { super::owner::draws_fatal() } else { super::has_screen() };
    if !shown {
        return;
    }
    let Some(draw) = drawable() else {
        return;
    };
    let fb: &KernelFramebuffer = &draw;
    let s = scale(fb);
    let line_h = LINE_H * s;
    let mut y = LOG_Y.load(Ordering::Relaxed);
    if y + line_h + 4 >= fb.height {
        // Full: the older half of the log moves up and the rest is cleared,
        // so the newest lines stay on screen and the band above is kept.
        let top = MIN_LOG_Y.load(Ordering::Relaxed).min(y);
        let unit = whole_rows(line_h, BAND_PITCH.load(Ordering::Relaxed));
        let shift = ((y - top) / 2 / unit * unit).max(unit);
        let shift = if shift > y - top { 0 } else { shift };
        if shift == 0 {
            fill_rect(fb, 0, top, fb.width, fb.height - top, 0x0000_0000);
            y = top;
        } else {
            scroll_up(fb, top, shift);
            y -= shift;
        }
    }
    // Under a panel console the lines start in its column, not indented.
    let mut x = if BAND_PITCH.load(Ordering::Relaxed) == 0 { 24 * s } else { 0 };
    draw_char(fb, x, y, b'[', color);
    x += 8 * s;
    for &b in tag.as_bytes() {
        draw_char(fb, x, y, b, color);
        x += 8 * s;
    }
    draw_char(fb, x, y, b']', color);
    x += 16 * s;
    for &b in msg.as_bytes() {
        if x + 8 * s >= fb.width {
            break;
        }
        draw_char(fb, x, y, b, MSG_COLOR);
        x += 8 * s;
    }
    LOG_Y.store(y + line_h, Ordering::Relaxed);
}

/// The least shift that is whole rows of the log and of the console drawn
/// above it, so no line is cut in two.
pub(super) fn whole_rows(line_h: u32, pitch: u32) -> u32 {
    let (mut a, mut b) = (line_h, pitch);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    if pitch == 0 {
        line_h
    } else {
        line_h / a * pitch
    }
}

/// The height of one log line on this panel.
pub(super) fn line_height(fb: &KernelFramebuffer) -> u32 {
    LINE_H * scale(fb)
}
