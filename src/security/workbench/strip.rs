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

//! The consent strip: a band across the bottom of the screen that only the
//! kernel draws, holding the change asked for, the code and what has been
//! typed. It is drawn only on a framebuffer the kernel writes last, the
//! console (`framebuffer::drawable`), where the frames of the compositor reach
//! the screen through the kernel present and never cover these rows while
//! a code is shown (graphics_present/blit.rs). Nothing here allocates, and
//! every pixel goes through the console bounds-checked writes.

use crate::kernel_core::init::framebuffer::{hidpi::scale_for, KernelFramebuffer};
use crate::sys::boot_log::{fill_rect, scale};

use super::rule::answer::{Entry, DIGITS};

#[path = "strip_line.rs"]
mod line;
pub(super) use line::{Line, LINE_MAX};
#[path = "strip_paint.rs"]
mod paint;
pub(crate) use paint::Rows;
use paint::{Console, Paint};

const BACK: u32 = 0x0010_1830;
const EDGE: u32 = 0x00F0_C040;
const TITLE: u32 = 0x00F0_C040;
const TEXT: u32 = 0x00F0_F0F0;
const CODE: u32 = 0x00FF_FFFF;
const HINT: u32 = 0x00A8_B4C8;

/// Font rows in the band: an edge, three lines of text, and margins.
const BAND_ROWS: u32 = 76;

/// The first row of the band on `fb`.
pub(super) fn top(fb: &KernelFramebuffer) -> u32 {
    fb.height.saturating_sub(BAND_ROWS * scale(fb))
}

/// The code as six digits, leading zeros kept.
fn six(code: u32) -> [u8; DIGITS as usize] {
    let mut out = [b'0'; DIGITS as usize];
    let mut v = code;
    let mut k = out.len();
    while k > 0 {
        k -= 1;
        out[k] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    out
}

/// What has been typed, as one mark per digit and a gap per digit to go.
/// Marks, not the digits: someone behind the person learns no more than
/// the strip already shows.
fn typed(e: Entry) -> [u8; DIGITS as usize] {
    let mut out = [b'_'; DIGITS as usize];
    let mut i = 0;
    while i < e.len as usize && i < out.len() {
        out[i] = b'*';
        i += 1;
    }
    out
}

/// The whole band on the console: the change, the code and the answer so
/// far.
pub(super) fn draw(fb: &KernelFramebuffer, what: &Line, code: u32, e: Entry) {
    let y0 = top(fb);
    paint_band(&mut Console(fb), y0, fb.height - y0, what, code, e);
}

/// The band alone, `rows` of it from the top of `p`: what the driver that
/// holds the screen is handed to show (ask/band.rs).
pub(crate) fn draw_rows(p: &mut Rows, rows: u32, what: &Line, code: u32, e: Entry) {
    paint_band(p, 0, rows, what, code, e);
}

/// The rows of the band on a screen of `width` by `height`, and its first
/// row, at the scale the console would draw it.
pub(crate) fn band_of(width: u32, height: u32) -> (u32, u32) {
    let rows = BAND_ROWS * scale_for(width, height);
    (height.saturating_sub(rows), rows.min(height))
}

fn paint_band(p: &mut impl Paint, y0: u32, rows: u32, what: &Line, code: u32, e: Entry) {
    let s = p.scale();
    let w = p.width();
    p.fill(0, y0, w, rows, BACK);
    p.fill(0, y0, w, (2 * s).min(rows), EDGE);
    let x = 16 * s;
    p.text(x, y0 + 8 * s, b"NONOS asks you to approve a change to your workbenches:", TITLE);
    p.text(x, y0 + 28 * s, what.as_bytes(), TEXT);
    let mut after = p.text(x, y0 + 48 * s, b"To approve, type ", HINT);
    after = p.text(after, y0 + 48 * s, &six(code), CODE);
    after = p.text(after, y0 + 48 * s, b" and Enter. Esc declines.   ", HINT);
    p.text(after, y0 + 48 * s, &typed(e), CODE);
}

/// The band blanked: nothing of the code stays in the framebuffer.
pub(super) fn erase(fb: &KernelFramebuffer) {
    let y0 = top(fb);
    fill_rect(fb, 0, y0, fb.width, fb.height - y0, 0);
}
