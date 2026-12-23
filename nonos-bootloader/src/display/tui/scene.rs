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

//! The scene behind a screen: its art covering the display, cropped, never
//! stretched, and the shades over it that keep the text readable. The shades
//! are data in the units of a screen (screen/mod.rs), so they cover the text
//! at every size of display.

use alloc::vec::Vec;

use super::canvas::blend;
use super::nxa::Art;

/// The size every piece of art is drawn at.
pub const ART_W: i32 = 1920;
pub const ART_H: i32 = 1080;

/// Where the art lies on the display: scaled to cover it, and what does not
/// fit cropped from the left, `lean` thousandths of it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cover {
    pub scale: f32,
    pub x: f32,
    pub y: f32,
}

impl Cover {
    pub fn new(w: i32, h: i32, lean: i32) -> Cover {
        let scale = (w as f32 / ART_W as f32).max(h as f32 / ART_H as f32);
        Cover {
            scale,
            x: (w as f32 - ART_W as f32 * scale) * lean as f32 / 1000.0,
            y: (h as f32 - ART_H as f32 * scale) * 0.5,
        }
    }

    /// Where the point (`x`, `y`) of the art lies on the display.
    pub fn at(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.scale, self.y + y * self.scale)
    }
}

/// One shade, its opacity in thousandths. Left and Foot measure in the units
/// of a screen, Pool in display pixels, as it lies on the art.
#[derive(Clone, Copy, Debug)]
pub enum Shade {
    /// From the left edge: (distance, opacity) stops, the last held on.
    Left(&'static [(i32, i32)]),
    /// From the foot of the display up: how high it reaches, and its opacity
    /// at the foot.
    Foot(i32, i32),
    /// An ellipse about a point: its radii, how far out it is whole in
    /// thousandths, its opacity there; nothing at its edge.
    Pool { at: (i32, i32), radii: (i32, i32), whole: i32, opacity: i32 },
}

/// The colour every shade falls to.
pub const SHADE: u32 = 0xFF04_0608;

/// The opacity of `stops`, 0 to 255, at pixel `x`.
fn along(stops: &[(i32, i32)], unit: impl Fn(i32) -> i32, x: i32) -> u32 {
    let mut before: Option<(i32, i32)> = None;
    for (at, o) in stops.iter().map(|&(at, o)| (unit(at), o)) {
        if x < at {
            let o = before.map_or(o, |(a, p)| p + (o - p) * (x - a) / (at - a).max(1));
            return byte(o);
        }
        before = Some((at, o));
    }
    byte(before.map_or(0, |(_, o)| o))
}

/// Thousandths as 0 to 255.
fn byte(o: i32) -> u32 {
    ((o.clamp(0, 1000) * 255 + 500) / 1000) as u32
}

/// Fill `out`, the display `w` wide from its row `y0`, with `art` under
/// `shades`; plain SHADE where there is no art. `unit` turns the units of a
/// screen into pixels.
pub fn paint(
    out: &mut [u32],
    (w, h): (i32, i32),
    y0: i32,
    art: Option<&Art>,
    cover: Cover,
    shades: &[Shade],
    unit: impl Fn(i32) -> i32 + Copy,
) {
    let Some(art) = art.filter(|a| a.w > 1 && a.h > 1 && a.px.len() == a.w * a.h) else {
        out.fill(SHADE);
        return;
    };
    let step = 1.0 / cover.scale;
    let place = |d: i32, off: f32, n: usize| {
        let s = ((d as f32 + 0.5 - off) * step - 0.5).clamp(0.0, (n - 1) as f32);
        let i = (s as usize).min(n - 2);
        (i as i32, ((s - i as f32) * 256.0 + 0.5) as i32)
    };
    let line: Vec<(i32, i32)> = (0..w).map(|x| place(x, cover.x, art.w)).collect();
    for (row, px) in out.chunks_mut(w as usize).enumerate() {
        let y = y0 + row as i32;
        let (sy, fy) = place(y, cover.y, art.h);
        let (a, b) = (&art.px[sy as usize * art.w..], &art.px[(sy as usize + 1) * art.w..]);
        for (p, &(sx, fx)) in px.iter_mut().zip(&line) {
            let sx = sx as usize;
            *p = if fx == 0 && fy == 0 {
                a[sx]
            } else {
                let q = [a[sx], a[sx + 1], b[sx], b[sx + 1]];
                quad(q, fx as u32, fy as u32)
            };
        }
        for s in shades {
            shade(px, y, h, s, unit);
        }
    }
}

/// Four neighbours mixed by the 1/256 the sample lies right and down.
fn quad(q: [u32; 4], fx: u32, fy: u32) -> u32 {
    let ch = |shift: u32| {
        let v = q.map(|p| p >> shift & 0xFF);
        let top = v[0] * (256 - fx) + v[1] * fx;
        let low = v[2] * (256 - fx) + v[3] * fx;
        ((top * (256 - fy) + low * fy + (1 << 15)) >> 16) << shift
    };
    0xFF00_0000 | ch(16) | ch(8) | ch(0)
}

/// Lay one shade over row `y` of a display `h` high.
fn shade(px: &mut [u32], y: i32, h: i32, s: &Shade, unit: impl Fn(i32) -> i32 + Copy) {
    match *s {
        Shade::Left(stops) => {
            for (x, p) in px.iter_mut().enumerate() {
                *p = blend(*p, SHADE, along(stops, unit, x as i32));
            }
        }
        Shade::Foot(high, opacity) => {
            let (high, up) = (unit(high).max(1), h - y);
            if up <= high {
                let a = byte(opacity * (high - up) / high);
                px.iter_mut().for_each(|p| *p = blend(*p, SHADE, a));
            }
        }
        Shade::Pool { at, radii, whole, opacity } => {
            let dy = (y - at.1).abs() * 1024 / radii.1.max(1);
            if dy >= 1024 {
                return;
            }
            let from = (at.0 - radii.0).max(0) as usize;
            let row = px.iter_mut().enumerate().skip(from).take(2 * radii.0.max(0) as usize);
            for (x, p) in row {
                let dx = (x as i32 - at.0).abs() * 1024 / radii.0.max(1);
                let far = ((dx * dx + dy * dy) as u32).isqrt() as i32 * 1000 / 1024;
                let o =
                    if far <= whole { opacity } else { opacity * (1000 - far) / (1000 - whole) };
                *p = blend(*p, SHADE, byte(o));
            }
        }
    }
}
