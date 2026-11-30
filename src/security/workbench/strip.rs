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
//! console's (`framebuffer::drawable`), where the compositor's frames reach
//! the screen through the kernel's present and never cover these rows while
//! a code is shown (graphics_present/blit.rs). Nothing here allocates, and
//! every pixel goes through the console's bounds-checked writes.

use crate::kernel_core::init::framebuffer::KernelFramebuffer;
use crate::sys::boot_log::{draw_text, fill_rect, scale};

use super::rule::answer::{Entry, DIGITS};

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

/// One line of text, built without allocating.
pub(super) struct Line {
    bytes: [u8; 128],
    len: usize,
}

impl Line {
    pub(super) const fn new() -> Self {
        Self { bytes: [0; 128], len: 0 }
    }

    pub(super) fn text(&mut self, s: &[u8]) -> &mut Self {
        for &b in s {
            if self.len == self.bytes.len() {
                break;
            }
            self.bytes[self.len] = b;
            self.len += 1;
        }
        self
    }

    pub(super) fn dec(&mut self, mut v: u64) -> &mut Self {
        let mut d = [0u8; 20];
        let mut k = d.len();
        loop {
            k -= 1;
            d[k] = b'0' + (v % 10) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        self.text(&d[k..])
    }

    pub(super) fn hex(&mut self, v: u64) -> &mut Self {
        let mut d = [0u8; 18];
        d[0] = b'0';
        d[1] = b'x';
        for i in 0..16 {
            let nib = ((v >> (60 - 4 * i)) & 0xF) as u8;
            d[2 + i] = if nib < 10 { b'0' + nib } else { b'a' + nib - 10 };
        }
        self.text(&d)
    }

    fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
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

/// The whole band: the change, the code and the answer so far.
pub(super) fn draw(fb: &KernelFramebuffer, what: &Line, code: u32, e: Entry) {
    let s = scale(fb);
    let y0 = top(fb);
    fill_rect(fb, 0, y0, fb.width, fb.height - y0, BACK);
    fill_rect(fb, 0, y0, fb.width, (2 * s).min(fb.height - y0), EDGE);
    let x = 16 * s;
    draw_text(fb, x, y0 + 8 * s, b"NONOS asks you to approve a change to your workbenches:", TITLE);
    draw_text(fb, x, y0 + 28 * s, what.as_bytes(), TEXT);
    let mut after = draw_text(fb, x, y0 + 48 * s, b"To approve, type ", HINT);
    after = draw_text(fb, after, y0 + 48 * s, &six(code), CODE);
    after = draw_text(fb, after, y0 + 48 * s, b" and Enter. Esc declines.   ", HINT);
    draw_text(fb, after, y0 + 48 * s, &typed(e), CODE);
}

/// The band blanked: nothing of the code stays in the framebuffer.
pub(super) fn erase(fb: &KernelFramebuffer) {
    let y0 = top(fb);
    fill_rect(fb, 0, y0, fb.width, fb.height - y0, 0);
}
