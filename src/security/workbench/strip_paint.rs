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
//! Where the strip is painted: the console framebuffer the kernel writes
//! last, or the rows handed to the driver that holds the screen once a GPU
//! driver has taken the scanout (ask/band.rs). Both are painted by the same
//! layout (strip.rs), so the person reads the same band either way.

use crate::kernel_core::init::framebuffer::{KernelFramebuffer, Packing};
use crate::sys::boot_log::{draw_text, fill_rect, get_char_bitmap, scale};

pub(super) trait Paint {
    fn width(&self) -> u32;
    fn scale(&self) -> u32;
    fn fill(&mut self, x: u32, y: u32, w: u32, h: u32, rgb: u32);
    /// The text from `x` along row `y`; returns the column after it.
    fn text(&mut self, x: u32, y: u32, text: &[u8], rgb: u32) -> u32;
}

pub(super) struct Console<'a>(pub(super) &'a KernelFramebuffer);

impl Paint for Console<'_> {
    fn width(&self) -> u32 {
        self.0.width
    }
    fn scale(&self) -> u32 {
        scale(self.0)
    }
    fn fill(&mut self, x: u32, y: u32, w: u32, h: u32, rgb: u32) {
        fill_rect(self.0, x, y, w, h, rgb);
    }
    fn text(&mut self, x: u32, y: u32, text: &[u8], rgb: u32) -> u32 {
        draw_text(self.0, x, y, text, rgb)
    }
}

/// The band alone, `width` pixels by `px.len() / width` rows, as B,G,R,X
/// words: the layout of the surfaces a display driver shows. `scale` is
/// that of the whole screen, so the band matches the one the console draws.
pub(crate) struct Rows<'a> {
    px: &'a mut [u32],
    width: u32,
    scale: u32,
}

impl<'a> Rows<'a> {
    pub(crate) fn new(px: &'a mut [u32], width: u32, scale: u32) -> Self {
        Self { px, width, scale }
    }

    fn put(&mut self, x: u32, y: u32, word: u32) {
        if x >= self.width {
            return;
        }
        let at =
            (y as usize).checked_mul(self.width as usize).and_then(|r| r.checked_add(x as usize));
        if let Some(p) = at.and_then(|i| self.px.get_mut(i)) {
            *p = word;
        }
    }
}

impl Paint for Rows<'_> {
    fn width(&self) -> u32 {
        self.width
    }
    fn scale(&self) -> u32 {
        self.scale
    }
    fn fill(&mut self, x: u32, y: u32, w: u32, h: u32, rgb: u32) {
        let word = Packing::Bgrx.pack(rgb);
        for dy in 0..h {
            for dx in 0..w {
                self.put(x.saturating_add(dx), y.saturating_add(dy), word);
            }
        }
    }
    fn text(&mut self, x0: u32, y: u32, text: &[u8], rgb: u32) -> u32 {
        let (word, s) = (Packing::Bgrx.pack(rgb), self.scale);
        let advance = 8 * s;
        let mut x = x0;
        for &b in text {
            if x.saturating_add(advance) >= self.width {
                break;
            }
            for (row, bits) in (0u32..).zip(get_char_bitmap(b)) {
                for col in (0..8u32).filter(|c| (bits >> (7 - c)) & 1 == 1) {
                    self.fill_glyph_pixel(
                        x.saturating_add(col * s),
                        y.saturating_add(row * s),
                        word,
                    );
                }
            }
            x = x.saturating_add(advance);
        }
        x
    }
}

impl Rows<'_> {
    fn fill_glyph_pixel(&mut self, x: u32, y: u32, word: u32) {
        for dy in 0..self.scale {
            for dx in 0..self.scale {
                self.put(x.saturating_add(dx), y.saturating_add(dy), word);
            }
        }
    }
}
