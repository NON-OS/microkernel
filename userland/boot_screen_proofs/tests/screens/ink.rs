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

//! What a frame drew over the bare atmosphere, and where.

use boot_screen_proofs::display::fx::fill_atmosphere;
use boot_screen_proofs::screen::{shoot, Shot};

/// The ground every screen paints first, at `w` by `h`.
pub fn ground(w: u32, h: u32) -> Shot {
    shoot(w, h, 0, fill_atmosphere)
}

/// The smallest rectangle (x0, y0, x1, y1), ends exclusive, holding every
/// pixel `shot` drew that differs from `ground`; None for a bare frame.
pub fn inked(shot: &Shot, ground: &Shot) -> Option<(u32, u32, u32, u32)> {
    inked_above(shot, ground, shot.h)
}

/// `inked`, over the rows above `limit` only.
pub fn inked_above(shot: &Shot, ground: &Shot, limit: u32) -> Option<(u32, u32, u32, u32)> {
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for y in 0..limit.min(shot.h) {
        for x in 0..shot.w {
            if shot.at(x, y) != ground.at(x, y) {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
    }
    (x1 > 0).then_some((x0, y0, x1, y1))
}

/// How many pixels differ between two frames of one size.
pub fn changed(a: &Shot, b: &Shot) -> usize {
    a.px.iter().zip(&b.px).filter(|(p, q)| (*p ^ *q) & 0x00FF_FFFF != 0).count()
}

/// The inked rectangle keeps a margin of at least 1/64 of the short side
/// from every edge: nothing is cut off and nothing touches the bezel.
pub fn assert_inside(name: &str, shot: &Shot, ink: (u32, u32, u32, u32)) {
    let m = shot.w.min(shot.h) / 64;
    let (x0, y0, x1, y1) = ink;
    assert!(
        x0 >= m && y0 >= m && x1 + m <= shot.w && y1 + m <= shot.h,
        "{name} at {}x{}: ink {ink:?} is within {m} px of an edge",
        shot.w,
        shot.h
    );
}
