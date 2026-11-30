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

//! A text console on the framebuffer iBoot leaves lit, so the stage can say
//! what it found and where it stopped on a machine with no serial cable.
//!
//! Glyphs are the kernel's boot log font (src/sys/boot_log/font), 8 by 16,
//! drawn twice their size for a Retina panel. Pixels are 32 bits: iBoot's
//! framebuffers are 30-bit colour packed into 32 (depth 30) or plain
//! 8-bit channels (depth 32), as m1n1 reads them; any other depth is left
//! alone. This module only computes and writes into the slice it is given.

use crate::sys::boot_log::glyph;

const SCALE: usize = 2;
pub const CELL_W: usize = 8 * SCALE;
pub const CELL_H: usize = 16 * SCALE;

pub struct Console<'a> {
    fb: &'a mut [u32],
    /// Pixels from one row to the next.
    stride: usize,
    width: usize,
    height: usize,
    fg: u32,
    col: usize,
    row: usize,
}

impl<'a> Console<'a> {
    /// A console over `fb`, a framebuffer `width` by `height` pixels whose
    /// rows are `stride_bytes` apart, at colour depth `depth`. `None` when
    /// the depth is not one drawn here or the sizes do not fit the slice.
    pub fn new(
        fb: &'a mut [u32],
        width: usize,
        height: usize,
        stride_bytes: usize,
        depth: u64,
    ) -> Option<Self> {
        let fg = match depth & 0xff {
            30 => 0x3fff_ffff,
            32 => 0x00ff_ffff,
            _ => return None,
        };
        if !stride_bytes.is_multiple_of(4) {
            return None;
        }
        let stride = stride_bytes / 4;
        let rows_needed = height.checked_sub(1)?.checked_mul(stride)?.checked_add(width)?;
        if width == 0 || stride < width || rows_needed > fb.len() {
            return None;
        }
        Some(Self { fb, stride, width, height, fg, col: 0, row: 0 })
    }

    pub fn columns(&self) -> usize {
        self.width / CELL_W
    }

    pub fn rows(&self) -> usize {
        self.height / CELL_H
    }

    fn glyph(&mut self, ch: u8) {
        let bitmap = glyph(ch);
        let (x0, y0) = (self.col * CELL_W, self.row * CELL_H);
        for (gy, bits) in bitmap.iter().enumerate() {
            for gx in 0..8 {
                let on = bits & (0x80 >> gx) != 0;
                let colour = if on { self.fg } else { 0 };
                for dy in 0..SCALE {
                    let y = y0 + gy * SCALE + dy;
                    let line = y * self.stride + x0 + gx * SCALE;
                    self.fb[line..line + SCALE].fill(colour);
                }
            }
        }
    }

    /// Write `text`, wrapping at the right edge; a newline starts the next
    /// row. Past the last row nothing more is drawn: the first lines, which
    /// say what the stage found, are kept rather than scrolled away.
    pub fn write(&mut self, text: &[u8]) {
        for &ch in text {
            if self.row >= self.rows() {
                return;
            }
            if ch == b'\n' {
                self.col = 0;
                self.row += 1;
                continue;
            }
            if self.col >= self.columns() {
                self.col = 0;
                self.row += 1;
                if self.row >= self.rows() {
                    return;
                }
            }
            self.glyph(ch);
            self.col += 1;
        }
    }

    /// The bytes from the framebuffer's start to the end of the row being
    /// written, and no further than the framebuffer: what a write so far may
    /// have touched, for the stage to clean out to memory.
    pub fn drawn_bytes(&self) -> usize {
        ((self.row + 1) * CELL_H * self.stride).min(self.fb.len()) * 4
    }

    /// `v` in hex, 0x and no leading zeros.
    pub fn hex(&mut self, v: u64) {
        let mut buf = [0u8; 18];
        buf[..2].copy_from_slice(b"0x");
        let digits = ((64 - v.leading_zeros()) as usize).div_ceil(4).max(1);
        for i in 0..digits {
            let d = ((v >> (4 * (digits - 1 - i))) & 0xf) as u8;
            buf[2 + i] = if d < 10 { b'0' + d } else { b'a' + d - 10 };
        }
        self.write(&buf[..2 + digits]);
    }

    pub fn dec(&mut self, mut v: u64) {
        let mut buf = [0u8; 20];
        let mut at = buf.len();
        loop {
            at -= 1;
            buf[at] = b'0' + (v % 10) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        self.write(&buf[at..]);
    }
}
