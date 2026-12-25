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
//! The chosen art direction applied to the city just drawn, before the HUD
//! goes over it (nonos_toolkit::design::city_theme): its colour, a phosphor
//! persistence that leaves a fading trail behind what moves, and a scanline.
//! It changes how each record looks, never what is drawn.

use alloc::vec::Vec;

/// The tone and the persistence step, for the proofs (city_proofs
/// tests/frames/grade.rs), which grade a pixel by them alone.
#[cfg(test)]
pub use nonos_toolkit::design::city_theme::tone;
use nonos_toolkit::design::city_theme::CityTheme;

#[path = "grade_ink.rs"]
mod ink;
#[cfg(test)]
pub use ink::persist;
pub use ink::{brighter, cells, scale, trail as trail_px};

/// What the grade keeps between frames: the last graded frame, for the trail,
/// held only while the decoration moves; and the trail of the other size it
/// grades at (those of the neon picture, those of the frame), so a look switch takes back
/// a trail already made rather than a new block the size of the frame.
#[derive(Default)]
pub struct Grade {
    last: Vec<u32>,
    size: (usize, usize),
    other: (Vec<u32>, (usize, usize)),
    /// The row of cells a halved trail gathers (grade_ink.rs trail).
    acc: Vec<u32>,
    /// A row of the frame's inks, for a halved trail (rows_halved).
    inks: Vec<u32>,
    /// A picture graded at its size (`small`); `done`: the next `apply` skips.
    pub(super) copy: Vec<u32>,
    pub(super) done: bool,
    /// The heap the trail may take (None: no bound); short of it, no trail.
    pub room: Option<usize>,
}

/// For the proofs alone: grade a pixel at a time, as with no room for a row
/// of inks, so that way is held to the same picture too.
#[cfg(test)]
pub static EACH_PIXEL: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

#[cfg(test)]
fn each_pixel() -> bool {
    EACH_PIXEL.load(core::sync::atomic::Ordering::Relaxed)
}

#[cfg(not(test))]
fn each_pixel() -> bool {
    false
}

/// The room a trail is taken with beyond its own size, and short of which
/// a trail held is let go, so a look that needs the heap back (the neon
/// city buffers, after the model look) finds it rather than the reserve.
const SPARE: usize = 8 << 20;
/// Past this many pixels a trail cell holds a 2x2 block (4K: 8 MB, not 33).
pub const HALF_AT: usize = 4 << 20;

impl Grade {
    /// Grade the `w` by `h` pixels of `px`, rows `stride` apart, in `theme`.
    /// The trail is drawn only while `moving`: a still city leaves none, and
    /// its buffer is let go. A pixel the same as the one before it in its row
    /// takes that the ink of the one, which is the same colour computed once.
    pub fn apply(
        &mut self,
        theme: &CityTheme,
        (px, stride): (&mut [u32], usize),
        (w, h): (u32, u32),
        moving: bool,
    ) {
        let (w, h) = (w as usize, h as usize);
        if core::mem::take(&mut self.done) {
            return;
        }
        if !moving && self.size != (0, 0) {
            (self.last, self.size, self.other) = Default::default();
        }
        let (trail, half) = (moving && theme.persist > 0 && self.ready(w, h), w * h > HALF_AT);
        let odd = if theme.scanline > 0 { 256 - theme.scanline } else { 256 };
        let frame = (px, stride, w, h, odd);
        let inks = trail
            && !each_pixel()
            && self.inks.try_reserve(w.saturating_sub(self.inks.len())).is_ok();
        if inks {
            self.inks.resize(w, 0);
        }
        let cells = (&mut self.last[..], &mut self.acc[..]);
        match (trail, half) {
            (false, _) => rows::<false, false>(theme, frame, cells),
            (true, false) if inks => rows_whole(theme, frame, (cells.0, &mut self.inks)),
            (true, true) if inks => rows_halved(theme, frame, (cells.0, cells.1, &mut self.inks)),
            // With no room for a row of inks, the same picture a pixel at a time.
            (true, false) => rows::<true, false>(theme, frame, cells),
            (true, true) => rows::<true, true>(theme, frame, cells),
        }
    }

    /// Whether the buffer of the trail is the size of the frame, the other size taken
    /// back, else made so with room for it and SPARE (the other then kept);
    /// held, both let go under SPARE. Without it, no trail.
    fn ready(&mut self, w: usize, h: usize) -> bool {
        if self.size != (w, h) {
            core::mem::swap(&mut self.last, &mut self.other.0);
            core::mem::swap(&mut self.size, &mut self.other.1);
        }
        self.acc.resize(w.div_ceil(2), 0);
        let short = |need: usize| self.room.is_some_and(|r| r < need);
        if self.size == (w, h) && !short(SPARE) {
            return true;
        }
        let n = cells(w, h, w * h > HALF_AT);
        if short(n * 4 + SPARE) {
            (self.last, self.size, self.other) = Default::default();
            return false;
        }
        self.last.clear();
        if self.last.try_reserve_exact(n).is_err() {
            self.size = (0, 0);
            return false;
        }
        self.last.resize(n, 0);
        self.size = (w, h);
        true
    }
}

/// The frame graded row by row, a row taken as one slice: with the trail
/// (`TRAIL`) or without, its cells each a pixel or each a 2x2 block (`HALF`),
/// so neither is asked again at each pixel. A row that runs past the end
/// of `px` is graded as far as it goes and the frame ends there.
fn rows<const TRAIL: bool, const HALF: bool>(
    theme: &CityTheme,
    (px, stride, w, h, odd): (&mut [u32], usize, usize, usize, u32),
    (last, acc): (&mut [u32], &mut [u32]),
) {
    for y in 0..h {
        let dim = if y % 2 == 1 { odd } else { 256 };
        let Some(row) = px.get_mut(y * stride..) else { return };
        let n = row.len().min(w);
        let mut seen: Option<(u32, u32)> = None;
        for (x, p) in row[..n].iter_mut().enumerate() {
            let mut c = match seen {
                Some((was, ink)) if was == *p => ink,
                _ => theme.ink(*p),
            };
            seen = Some((*p, c));
            if TRAIL {
                c = trail_px((&mut *last, &mut *acc), c, theme.persist, (x, y), (w, h, HALF));
            }
            if dim != 256 {
                c = scale(c, dim);
            }
            // The alpha byte of the pixel kept, its colour graded.
            *p = (*p >> 24 << 24) | c;
        }
        if n < w {
            return;
        }
    }
}

/// `rows` with a trail of a cell to each pixel, in the passes of
/// `rows_halved`: the inks, each kept over its cell's fade and written
/// into the cell, then the scanline and the alpha byte.
fn rows_whole(
    theme: &CityTheme,
    (px, stride, w, h, odd): (&mut [u32], usize, usize, usize, u32),
    (last, inks): (&mut [u32], &mut [u32]),
) {
    let k = theme.persist;
    for y in 0..h {
        let dim = if y % 2 == 1 { odd } else { 256 };
        let Some(row) = px.get_mut(y * stride..) else { return };
        let n = row.len().min(w);
        let (row, inks) = (&mut row[..n], &mut inks[..n]);
        ink_row(theme, row, inks);
        for (c, cell) in inks.iter_mut().zip(last[y * w..][..n].iter_mut()) {
            *c = brighter(*c, scale(*cell, k));
            *cell = *c;
        }
        out_row(row, inks, dim);
        if n < w {
            return;
        }
    }
}

/// The ink of each pixel of `row` into `inks`; a pixel the same as the one
/// before it takes that one's ink, the same colour worked out once.
fn ink_row(theme: &CityTheme, row: &[u32], inks: &mut [u32]) {
    let mut seen: Option<(u32, u32)> = None;
    for (ink, &p) in inks.iter_mut().zip(row.iter()) {
        *ink = match seen {
            Some((was, ink)) if was == p => ink,
            _ => theme.ink(p),
        };
        seen = Some((p, *ink));
    }
}

/// The graded colours back into `row`, at `dim` of 256 for the scanline,
/// each pixel's alpha byte kept.
fn out_row(row: &mut [u32], inks: &[u32], dim: u32) {
    for (p, &c) in row.iter_mut().zip(inks.iter()) {
        let c = if dim != 256 { scale(c, dim) } else { c };
        *p = (*p >> 24 << 24) | c;
    }
}

/// `rows` with a trail of 2x2 cells, each row graded in three passes over
/// it, each simple enough for the compiler to take several pixels at once:
/// the ink of each pixel into `inks`; a pair of pixels at a time, both in
/// one cell, the cell's fade from the frame before worked out once and each
/// pixel kept over it, the brightest of the pair gathered for the cell; and
/// the scanline and the pixel's alpha byte. Each pixel is the one `trail_px`
/// gives (grade_ink.rs), and the cell is written with the brightest of its
/// block once its last pixel is graded.
fn rows_halved(
    theme: &CityTheme,
    (px, stride, w, h, odd): (&mut [u32], usize, usize, usize, u32),
    (last, acc, inks): (&mut [u32], &mut [u32], &mut [u32]),
) {
    let across = w.div_ceil(2);
    let k = theme.persist;
    for y in 0..h {
        let dim = if y % 2 == 1 { odd } else { 256 };
        let Some(row) = px.get_mut(y * stride..) else { return };
        let n = row.len().min(w);
        let (row, inks) = (&mut row[..n], &mut inks[..n]);
        ink_row(theme, row, inks);
        let cells = &mut last[(y / 2) * across..][..across];
        let first = y % 2 == 0;
        let mut pairs = inks.chunks_exact_mut(2);
        for ((pair, cell), a) in (&mut pairs).zip(cells.iter_mut()).zip(acc.iter_mut()) {
            let held = scale(*cell, k);
            let (c0, c1) = (brighter(pair[0], held), brighter(pair[1], held));
            (pair[0], pair[1]) = (c0, c1);
            let top = brighter(c0, c1);
            *a = if first { top } else { brighter(*a, top) };
        }
        // A last pixel alone at an odd width is a block's last pixel in its row.
        let lone = pairs.into_remainder();
        if let Some(c) = lone.first_mut() {
            let j = n / 2;
            *c = brighter(*c, scale(cells[j], k));
            acc[j] = if first { *c } else { brighter(acc[j], *c) };
        }
        if y % 2 == 1 || y + 1 == h {
            // The cells whose block ends in this row: every pair whole, and
            // the lone last pixel where it is the frame's last column.
            let whole = n / 2 + usize::from(n % 2 == 1 && n == w);
            cells[..whole].copy_from_slice(&acc[..whole]);
        }
        out_row(row, inks, dim);
        if n < w {
            return;
        }
    }
}
