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

//! The ledger type: four roles, each drawn from a face rasterised for its
//! size at the optical step nearest the screen, kerned pair by pair, its
//! tracking in 1/64 px, and blended in linear light.

use super::atlas::{face, kern, Face};
use super::glyph::{coverage, glyph};
use super::linear::mix_linear;
use crate::display::gop::{get_dimensions, get_pixel, put_pixel};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Geist 500, 15 px at 1080 lines, in capitals.
    Label = 0,
    /// JetBrains Mono, 15 px: hashes, counts, times.
    Value = 1,
    /// The telemetry row: the value face, JetBrains Mono at 15 px.
    Telemetry = 2,
    /// Geist 500, 28 px: the VERIFIED line.
    Verified = 3,
    /// JetBrains Mono, 28 px: the time beside VERIFIED.
    Time = 4,
}

/// The ledger faces follow the 28 of the type scale, four to a step:
/// label, value (which the telemetry row shares), verified and time.
const FIRST: usize = 28;
const ROLES: usize = 4;
/// The optical steps in 1/1000 of the 1080 line size.
const STEPS: [u32; 7] = [710, 830, 1000, 1170, 1330, 1600, 2000];

/// The scale of the screen against 1080 lines, in 1/1000.
pub fn scale() -> u32 {
    get_dimensions().1 * 1000 / 1080
}

/// A length given at 1080 lines, at the size of this screen.
pub fn at(px: u32) -> u32 {
    (px * scale() + 500) / 1000
}

fn step() -> usize {
    let s = scale();
    (0..STEPS.len()).min_by_key(|&i| STEPS[i].abs_diff(s)).unwrap_or(2)
}

pub fn role_face(r: Role) -> Option<Face> {
    let i = match r {
        Role::Label => 0,
        Role::Value | Role::Telemetry => 1,
        Role::Verified => 2,
        Role::Time => 3,
    };
    face(FIRST + step() * ROLES + i)
}

/// The pen advance of `s` in 1/64 px, with `track64` after every glyph but
/// the last, calling `each` with the pen at every glyph.
fn walk(f: &Face, s: &[u8], track64: i32, mut each: impl FnMut(i64, u8)) -> i64 {
    let mut pen = 0i64;
    for (i, &c) in s.iter().enumerate() {
        let Some(g) = glyph(f, c) else { continue };
        each(pen, c);
        pen += g.adv64 as i64;
        if let Some(&next) = s.get(i + 1) {
            pen += (kern(f, c, next) + track64) as i64;
        }
    }
    pen
}

/// Draw `s` in role `r` with its line box top left at (x, y). Returns its
/// width in pixels.
pub fn set(x: u32, y: u32, s: &[u8], r: Role, color: u32, track64: i32) -> u32 {
    let Some(f) = role_face(r) else { return 0 };
    let start = (x as i64) << 6;
    let end = walk(&f, s, track64, |pen, c| {
        let Some(g) = glyph(&f, c) else { return };
        let gx = ((start + pen + 32) >> 6) + g.left as i64;
        let gy = y as i64 + g.top as i64;
        for row in 0..g.h {
            for col in 0..g.w {
                let a = coverage(&g, col, row) * 17;
                let (px, py) = (gx + col as i64, gy + row as i64);
                if a == 0 || px < 0 || py < 0 {
                    continue;
                }
                let (px, py) = (px as u32, py as u32);
                let o = if a >= 255 { color } else { mix_linear(get_pixel(px, py), color, a) };
                put_pixel(px, py, o);
            }
        }
    });
    ((end + 32) >> 6) as u32
}

/// The width `set` takes for `s`.
pub fn set_width(s: &[u8], r: Role, track64: i32) -> u32 {
    role_face(r).map_or(0, |f| ((walk(&f, s, track64, |_, _| {}) + 32) >> 6) as u32)
}

/// Line height and ascent of role `r`.
pub fn role_metrics(r: Role) -> Face {
    role_face(r).unwrap_or(Face::EMPTY)
}

/// Tracking of `milli_em` thousandths of an em in role `r`, in 1/64 px.
pub fn track(r: Role, milli_em: u32) -> i32 {
    (role_metrics(r).px * milli_em * 64 / 1000) as i32
}
