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

//! The boot scene as the loader runs it: the mark relit from its tile and
//! scaled onto the frame, over the backlight and the cipher field drawn at
//! a quarter of the size. Both are toned once at their own size; the screen
//! only blends (composite.rs). The cost follows the mark, not the screen.

use alloc::vec::Vec;

use crate::atlas::Atlas;
use crate::beat::{stage, Moment};
use crate::cipher::Field;
use crate::composite::{composite, Place};
use crate::pack_span::SPAN;
use crate::relight::{relight, Lit, Studio, ONE};
use crate::scene::{tone, EYE, FOCAL};
use crate::tile::Tile;

pub struct Runtime {
    tile: Tile,
    studio: Studio,
    atlas: Atlas,
    lit: Lit,
    tone: Vec<u8>,
    back: Vec<u64>,
    mark: Vec<u64>,
    /// The glyph distances as bytes, for the integer field.
    sdf: Vec<u8>,
    /// The light the mark was last lit under.
    key: Option<(i32, i32, i32, i32)>,
}

impl Runtime {
    pub fn new(tile: Tile) -> Runtime {
        let tone = (0..4 * ONE).map(|v| tone(v as f32 / ONE as f32) as u8).collect();
        let (studio, atlas, lit) = (Studio::new(), Atlas::build(), Lit { rgb: Vec::new() });
        let sdf = atlas.bytes();
        Runtime {
            tile,
            studio,
            atlas,
            lit,
            tone,
            back: Vec::new(),
            mark: Vec::new(),
            sdf,
            key: None,
        }
    }

    /// Linear light to display bytes, three channels to a word in 16 bit
    /// lanes: red at bit 32, green at 16, blue at 0.
    fn packed(&self, c: [u32; 3]) -> u64 {
        let t = |v: u32| self.tone[v.min(4 * ONE - 1) as usize] as u64;
        t(c[0]) << 32 | t(c[1]) << 16 | t(c[2])
    }

    /// Draw moment `m` into the `w` by `h` ARGB frame, rows `stride` apart.
    pub fn frame(&mut self, px: &mut [u32], stride: usize, w: u32, h: u32, m: &Moment<'_>) {
        let st = stage(m);
        /* The mark is lit again only when its light changes: between beats
        the light is settled and the last lit tile stands. */
        let q = |v: f32| (v * 1024.0) as i32;
        let key =
            (q(st.look.energy), st.look.sweep.map_or(i32::MIN, q), q(st.lit), q(st.look.halo));
        if self.key != Some(key) {
            relight(&self.tile, &self.studio, &st.look, st.lit, &mut self.lit);
            let mut mark = core::mem::take(&mut self.mark);
            mark.clear();
            mark.extend(self.lit.rgb.iter().map(|&c| self.packed(c)));
            self.mark = mark;
            self.key = Some(key);
        }
        /* The backlight and the cipher field, a quarter of the size. */
        let (qw, qh) = (w.div_ceil(4) as usize, h.div_ceil(4) as usize);
        let f = Field {
            look: &st.look,
            eye: EYE,
            t: st.t,
            reveal: st.reveal,
            data: st.data,
            px_angle: 8.0 / h as f32 / FOCAL,
            atlas: &self.atlas,
        };
        let mut lin = Vec::new();
        crate::fastfield::background(&f, &self.sdf, &mut lin, qw, qh, w, h);
        let lit_k = (st.lit * ONE as f32) as u32;
        let back: Vec<u64> =
            lin.iter().map(|c| self.packed(c.map(|v| (v * lit_k) >> 12))).collect();
        self.back = back;
        /* Where the tile lands: SPAN of the height, centred, risen. */
        let side = SPAN * h as f32;
        let rise = (1.0 - st.pose.assembled) * 0.35 * FOCAL / 3.9 * h as f32 * 0.5;
        let place = Place {
            x0: w as f32 * 0.5 - side * 0.5,
            y0: h as f32 * 0.5 - side * 0.5 + rise,
            scale: self.tile.size as f32 / side,
        };
        composite(px, stride, w, h, (&self.back, qw, qh), (&self.mark, &self.tile), place);
    }
}
