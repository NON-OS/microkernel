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

//! The mark baked once for a frame size: for every pixel whose ray meets
//! it, the surface record lighting needs, and how much of the pixel it
//! covers; for every pixel, the glow the ray gathered passing it. Edges get
//! four rays a pixel, so the outline is exact at any resolution. A frame
//! then only lights what was baked (frame.rs).

use alloc::vec;
use alloc::vec::Vec;

use crate::light::{surface, Surf};
use crate::ray::march;
use crate::scene::{ray, EYE};
use crate::solid::Pose;

pub struct Baked {
    pub w: u32,
    pub h: u32,
    pub surf: Vec<Option<Surf>>,
    /// Coverage of each pixel by the mark, 0 to 1.
    pub cover: Vec<f32>,
    pub glow: Vec<f32>,
    /// The shape of the backlight at each pixel, before its colour.
    pub back: Vec<f32>,
}

/// The pose the mark is baked in: still, turned a little toward the light.
pub const POSE: Pose = Pose { yaw: 0.36, pitch: 0.06, assembled: 1.0 };

fn sample(x: f32, y: f32, w: u32, h: u32) -> (Option<Surf>, f32) {
    let rd = ray(x, y, w, h);
    let hit = march(&POSE, EYE, rd);
    (hit.on_mark.then(|| surface(&POSE, EYE + rd * hit.t, rd)), hit.glow)
}

pub fn bake(w: u32, h: u32) -> Baked {
    let n = (w * h) as usize;
    let mut b = Baked {
        w,
        h,
        surf: vec![None; n],
        cover: vec![0.0; n],
        glow: vec![0.0; n],
        back: vec![0.0; n],
    };
    for y in 0..h {
        for x in 0..w {
            let (s, g) = sample(x as f32 + 0.5, y as f32 + 0.5, w, h);
            let i = (y * w + x) as usize;
            b.cover[i] = s.is_some() as u32 as f32;
            b.surf[i] = s;
            b.glow[i] = g;
            b.back[i] = crate::scene::backlight_shape(x as f32 + 0.5, y as f32 + 0.5, w, h);
        }
    }
    /* An edge: a pixel whose neighbour differs. Four rays settle it. */
    let hit = |x: u32, y: u32| b.surf[(y * w + x) as usize].is_some();
    let mut edges = Vec::new();
    for y in 1..h.saturating_sub(1) {
        for x in 1..w.saturating_sub(1) {
            let c = hit(x, y);
            if hit(x - 1, y) != c || hit(x + 1, y) != c || hit(x, y - 1) != c || hit(x, y + 1) != c
            {
                edges.push((x, y));
            }
        }
    }
    for (x, y) in edges {
        let (mut on, mut first) = (0u32, None);
        for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
            if let (Some(s), _) = sample(x as f32 + dx, y as f32 + dy, w, h) {
                on += 1;
                first = first.or(Some(s));
            }
        }
        let i = (y * w + x) as usize;
        b.cover[i] = on as f32 / 4.0;
        b.surf[i] = first;
    }
    b
}
