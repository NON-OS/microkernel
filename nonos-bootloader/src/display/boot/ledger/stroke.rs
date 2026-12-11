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

//! The official mark on the field, filled from the brand kit path
//! (nonos-brand-spec, logo.rs): while the checks run, a ghost of the
//! slashed zero that fills with cyan clockwise from its top, one share for
//! each check passed, so the mark is the progress; once every check has
//! passed, the whole mark, the cyan tile with the zero knocked out, and one
//! light across it.

use alloc::vec;

use super::model::{Ledger, Outcome};
use super::tone::{ghost, whole};
use crate::display::fx::mix;
use crate::display::gop::{get_dimensions, put_pixel};
use crate::display::ink::at;
use crate::display::ink::palette::CYAN;
use nonos_brand_spec::logo::{HEIGHT, PATH, WIDTH};
use nonos_brand_spec::path::Edges;

/// The mark box: left, top, width and height, in pixels, in the kit ratio:
/// 420 px tall at 1080 lines, centred across, its centre at 38% down: the
/// mark leads the screen, the zero alone about 180 px while checks run.
pub fn place() -> (u32, u32, u32, u32) {
    let (w, h) = get_dimensions();
    let mh = at(420);
    let mw = mh * WIDTH as u32 / HEIGHT as u32;
    (w / 2 - mw / 2, h * 38 / 100 - mh / 2, mw, mh)
}

/// The share of a turn clockwise from straight up, 0 to 1, of (dx, dy)
/// with y down.
pub fn turn(dx: f32, dy: f32) -> f32 {
    let (ax, ay) = (dx.abs(), dy.abs());
    let a = ax.min(ay) / ax.max(ay).max(1e-6);
    let r = a * (core::f32::consts::FRAC_PI_4 - (a - 1.0) * (0.2447 + 0.0663 * a));
    let base = if ax > ay { core::f32::consts::FRAC_PI_2 - r } else { r };
    let q = base / (core::f32::consts::PI * 2.0);
    match (dx >= 0.0, dy < 0.0) {
        (true, true) => q,
        (true, false) => 0.5 - q,
        (false, false) => 0.5 + q,
        (false, true) => 1.0 - q,
    }
}

pub fn draw(l: &Ledger) {
    let (x0, y0, mw, mh) = place();
    let (w, h) = (mw as usize, mh as usize);
    let (mut zero, mut tile) = (vec![0u8; w * h], vec![0u8; w * h]);
    Edges::of(PATH, 1, 16).fill(WIDTH, HEIGHT, w, h, &mut zero);
    let verified = l.outcome == Outcome::Verified;
    if verified {
        Edges::of(PATH, 0, 1).fill(WIDTH, HEIGHT, w, h, &mut tile);
    }
    let shown = match l.outcome {
        Outcome::Verified => 1.0,
        Outcome::Refused(_) => 0.0,
        Outcome::Running => l.fill(),
    };
    /* The centre of the zero, in the kit view box: the wipe turns about it. */
    let (cx, cy) = (223.15 / WIDTH * mw as f32, 249.7 / HEIGHT * mh as f32);
    for y in 0..mh {
        for x in 0..mw {
            let i = y as usize * w + x as usize;
            let (z, t) = (zero[i] as u32, tile[i] as u32);
            if z == 0 && t == 0 {
                continue;
            }
            let mut c = super::field::ground(x0 + x);
            if verified {
                /* The tile in cyan, the zero cut out of it. */
                c = mix(c, CYAN, t * (255 - z) / 255);
                if let Some(s) = l.sweep {
                    let across = (x * 600 + (mh - y) * 400 * mw / mh) / mw;
                    let k = (across as i32 - s as i32).unsigned_abs();
                    if k < 140 {
                        c = mix(c, whole(), (140 - k) * t * (255 - z) / 255 / 140 * 2 / 5);
                    }
                }
            } else if z > 0 {
                let lit = turn(x as f32 + 0.5 - cx, y as f32 + 0.5 - cy) < shown;
                c = mix(c, if lit { CYAN } else { ghost() }, z);
            }
            put_pixel(x0 + x, y0 + y, c);
        }
    }
}
