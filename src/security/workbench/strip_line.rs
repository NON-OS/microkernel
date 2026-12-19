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

//! One line of the consent strip (strip.rs), built without allocating, and
//! never shown cut: a line that ran past its bytes, or past the width of the
//! screen, is refused rather than drawn short.

use crate::kernel_core::init::framebuffer::KernelFramebuffer;
use crate::sys::boot_log::scale;

/// The most bytes a line holds.
pub(crate) const LINE_MAX: usize = 160;

/// One line of text, built without allocating.
pub(crate) struct Line {
    bytes: [u8; LINE_MAX],
    len: usize,
    /// Text was cut, or the line spoilt: never shown as if whole.
    cut: bool,
}

impl Line {
    pub(crate) const fn new() -> Self {
        Self { bytes: [0; LINE_MAX], len: 0, cut: false }
    }

    /// Mark the line as not to be shown.
    pub(crate) fn spoil(&mut self) {
        self.cut = true;
    }

    /// Whether `fb` shows the whole line, every byte of it, on one row.
    pub(crate) fn fits(&self, fb: &KernelFramebuffer) -> bool {
        self.fits_width(fb.width, scale(fb))
    }

    /// Whether a screen `width` wide, at `s` pixels a font pixel, shows the
    /// whole line on one row.
    pub(crate) fn fits_width(&self, width: u32, s: u32) -> bool {
        !self.cut && (16 + 8 * self.len as u32) * s < width
    }

    pub(crate) fn text(&mut self, s: &[u8]) -> &mut Self {
        for &b in s {
            if self.len == self.bytes.len() {
                self.cut = true;
                break;
            }
            self.bytes[self.len] = b;
            self.len += 1;
        }
        self
    }

    pub(crate) fn dec(&mut self, mut v: u64) -> &mut Self {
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

    pub(crate) fn hex(&mut self, v: u64) -> &mut Self {
        let mut d = [0u8; 18];
        d[0] = b'0';
        d[1] = b'x';
        for i in 0..16 {
            let nib = ((v >> (60 - 4 * i)) & 0xF) as u8;
            d[2 + i] = if nib < 10 { b'0' + nib } else { b'a' + nib - 10 };
        }
        self.text(&d)
    }

    pub(crate) fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}
