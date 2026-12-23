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
pub use ink::{cells, scale, trail as trail_px};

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
    /// A picture graded at its size (`small`); `done`: the next `apply` skips.
    pub(super) copy: Vec<u32>,
    pub(super) done: bool,
    /// The heap the trail may take (None: no bound); short of it, no trail.
    pub room: Option<usize>,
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
        for y in 0..h {
            let dim = if theme.scanline > 0 && y % 2 == 1 { 256 - theme.scanline } else { 256 };
            let mut seen: Option<(u32, u32)> = None;
            for x in 0..w {
                let Some(p) = px.get_mut(y * stride + x) else { return };
                let mut c = match seen {
                    Some((was, ink)) if was == *p => ink,
                    _ => theme.ink(*p),
                };
                seen = Some((*p, c));
                if trail {
                    let cells = (&mut self.last[..], &mut self.acc[..]);
                    c = trail_px(cells, c, theme.persist, (x, y), (w, h, half));
                }
                if dim != 256 {
                    c = scale(c, dim);
                }
                // The alpha byte of the pixel kept, its colour graded.
                *p = (*p >> 24 << 24) | c;
            }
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
