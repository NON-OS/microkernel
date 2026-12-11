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
//! The name sign of a building (art bible, section 5): the name of its file, without
//! its extension, as much of it as the height of the tower holds, read down a
//! dark panel on its left front in the city
//! own lettering, lit in the colour of its state: red while its tests fail,
//! magenta while an agent works in it, cyan once its tests all pass, and a
//! dim warm standby otherwise.

use super::building::Spec;
use super::facade::Spot;
use super::gbuf::Texel;
use super::glyphs::{self, H, W};
use super::palette::*;

/// The most letters a sign holds.
pub const LETTERS: usize = 8;

/// The letters of a sign from the path of a file: the name after the last slash, up
/// to its first dot, only the marks the lettering has.
pub fn letters(path: &str) -> ([u8; LETTERS], u8) {
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name.split('.').next().unwrap_or(name);
    let mut out = [b' '; LETTERS];
    let mut n = 0;
    for c in stem.bytes().filter(|&c| glyphs::has(c) && c != b' ').take(LETTERS) {
        out[n] = c;
        n += 1;
    }
    (out, n as u8)
}

/// The sign colour for `s`, and how brightly it burns, of 256.
fn colour(s: &Spec) -> (u32, u32) {
    match s.state {
        st if st.failing => (RED, 256),
        st if st.busy => (MAGENTA, 256),
        st if st.lit >= s.floors => (CYAN, 256),
        _ => (LAMP, 30),
    }
}

/// The pixel of the sign at `p` on the left front, if the sign covers it.
pub fn sign(s: &Spec, p: Spot) -> Option<Texel> {
    let from = p.top - 3;
    let n = (s.sign.1 as i64).min((from - 6 - 1) / (H + 1));
    let rows = n * (H + 1) + 1;
    let (x, y) = (p.across - 1, from - p.up);
    if n == 0
        || p.width < W + 4
        || !(0..W + 2).contains(&x)
        || !(0..rows).contains(&y)
        || from - rows < 6
    {
        return None;
    }
    let (c, k) = colour(s);
    if p.out >= 1 {
        // Too far to read: the light of the panel as a strip of its colour.
        return Some(Texel { albedo: scale(c, k / 2), emit: scale(ramp(c).glow, k * 3 / 4) });
    }
    let (glyph, gy) = ((y - 1) / (H + 1), (y - 1) % (H + 1));
    let lit = y >= 1 && gy < H && glyphs::on(s.sign.0[glyph as usize], x - 1, gy);
    Some(match lit {
        true => Texel { albedo: scale(c, k), emit: scale(ramp(c).hot, k) },
        false => Texel { albedo: VOID, emit: scale(ramp(c).spill, k / 2) },
    })
}
