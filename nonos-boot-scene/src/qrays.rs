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

//! Light rays in integers at a quarter of the frame: what shines behind the
//! mark, with the mark itself dark, walked toward the light from every
//! sample and gathered as it fades, so the counters of the Ø stream light
//! and its strokes cast their shadows through the field.

use alloc::vec::Vec;

const STEPS: u32 = 16;
/// Each step keeps 0.94 squared of the light: 3620 of 4096.
const DECAY: u32 = 3620;

/// Add rays from (cx, cy), in samples, to `lin`, `qw` by `qh`, as bright
/// as `gain` in 4096ths; `dark` says which samples the mark covers.
pub fn add(
    lin: &mut [[u32; 3]],
    qw: usize,
    qh: usize,
    cx: f32,
    cy: f32,
    gain: u32,
    dark: impl Fn(usize, usize) -> bool,
) {
    let src: Vec<[u32; 3]> =
        (0..qw * qh).map(|i| if dark(i % qw, i / qw) { [0; 3] } else { lin[i] }).collect();
    let (cxf, cyf) = ((cx * 256.0) as i32, (cy * 256.0) as i32);
    for y in 0..qh {
        for x in 0..qw {
            let (px, py) = ((x as i32) << 8, (y as i32) << 8);
            let (dx, dy) = ((cxf - px) / STEPS as i32, (cyf - py) / STEPS as i32);
            let (mut sx, mut sy, mut decay, mut acc) = (px, py, 4096u32, [0u32; 3]);
            for _ in 0..STEPS {
                sx += dx;
                sy += dy;
                let (ix, iy) = ((sx >> 8) as usize, (sy >> 8) as usize);
                if ix < qw && iy < qh {
                    let s = src[iy * qw + ix];
                    for c in 0..3 {
                        acc[c] += (s[c] * decay) >> 12;
                    }
                }
                decay = (decay * DECAY) >> 12;
            }
            let o = &mut lin[y * qw + x];
            for c in 0..3 {
                o[c] += ((acc[c] / STEPS) * gain) >> 12;
            }
        }
    }
}
