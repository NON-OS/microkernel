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
//! Round things, lit from the left: a dome, an upright drum, a flat ring
//! lying on the ground. Square roots are taken on integers.

use super::frame::{mix, Frame};

pub fn isqrt(v: i64) -> i32 {
    if v <= 0 {
        return 0;
    }
    let (mut x, mut y) = (v, (v + 1) / 2);
    while y < x {
        x = y;
        y = (x + v / x) / 2;
    }
    x as i32
}

/// Light across a round surface at `dx` of radius `r`: full on the left
/// limb, falling to a third on the right.
fn across(c: u32, dx: i32, r: i32) -> u32 {
    let t = ((dx + r) * 256 / (2 * r).max(1)).clamp(0, 256) as u32;
    mix(c, mix(0xFF00_0000, c, 86), t)
}

/// A dome of radius `r` sitting on row `base`, centred on `cx`, a little
/// flattened as it is seen from above.
pub fn dome(f: &mut Frame, cx: i32, base: i32, r: i32, c: u32) {
    let ry = r * 7 / 8;
    for dy in 0..ry {
        let w = isqrt(
            (r as i64 * r as i64) * (ry as i64 * ry as i64 - dy as i64 * dy as i64)
                / (ry as i64 * ry as i64).max(1),
        );
        let crown = (dy * 60 / ry.max(1)) as u32;
        for dx in -w..w {
            f.put(cx + dx, base - dy, mix(across(c, dx, r), 0xFFFF_FFFF, crown / 3));
        }
    }
}

/// An upright drum: a cylinder of radius `r`, `h` tall, on the ellipse at
/// (cx, base), its top a lighter ellipse.
pub fn drum(f: &mut Frame, cx: i32, base: i32, r: i32, h: i32, c: u32, top: u32) {
    let ry = (r / 2).max(1);
    for dx in -r..r {
        let e = isqrt(
            (r as i64 * r as i64 - dx as i64 * dx as i64) * (ry as i64 * ry as i64)
                / (r as i64 * r as i64).max(1),
        );
        f.vspan(cx + dx, base - h - e, base + e, across(c, dx, r));
        f.vspan(cx + dx, base - h - e, base - h + e, top);
    }
}

/// A ring lying flat: the ellipse of radius `r` round (cx, cy), `t` thick.
pub fn ring(f: &mut Frame, cx: i32, cy: i32, r: i32, t: i32, c: u32) {
    let (ro, ri) = (r as i64 * r as i64, ((r - t).max(0) as i64).pow(2));
    for dy in -r / 2..=r / 2 {
        for dx in -r..=r {
            let d = dx as i64 * dx as i64 + 4 * dy as i64 * dy as i64;
            if d <= ro && d >= ri {
                f.put(cx + dx, cy + dy, c);
            }
        }
    }
}

/// The point `i` of `steps` round a circle, as (sin, cos) in 1024ths, from
/// a quarter-wave table walked by integers.
pub fn unit_circle(i: i32, steps: i32) -> (i32, i32) {
    const QUARTER: [i32; 17] =
        [0, 100, 200, 297, 392, 483, 569, 650, 724, 792, 851, 903, 946, 980, 1004, 1019, 1024];
    let turn = (i.rem_euclid(steps.max(1)) * 64 / steps.max(1)) as usize;
    let sin = |t: usize| match t / 16 {
        0 => QUARTER[t % 16],
        1 => QUARTER[16 - t % 16],
        2 => -QUARTER[t % 16],
        _ => -QUARTER[16 - t % 16],
    };
    (sin(turn), sin((turn + 16) % 64))
}
