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
//! The paving of the street: a raised pavement around the plots of every block, and
//! the dashed centre lines of the road that runs past it.

use super::camera::Camera;
use super::draw::quad;
use super::surface::{by_night, Flat};
use super::target::Target;
use super::trig::v3;
use crate::render::palette::LANE;

/// The pavement width past the plots, and the height of its kerb.
pub const PAVEMENT: i64 = 420;
pub const KERB: i64 = 16;
/// A centre-line dash and the gap after it.
const DASH: i64 = 520;
const GAP: i64 = 700;

fn rect(t: &mut Target, cam: &Camera, (x0, z0): (i64, i64), (x1, z1): (i64, i64), y: i64, c: u32) {
    let k = [v3(x0, y, z0), v3(x1, y, z0), v3(x1, y, z1), v3(x0, y, z1)];
    quad(t, cam, k, [(0, 0); 4], &Flat(c));
}

/// The pavement around plots from (x0, z0) `plots` wide, and the dashes of
/// the road beyond them, which is `road` wide.
pub fn paving(t: &mut Target, cam: &Camera, (x0, z0): (i64, i64), plots: i64, road: i64) {
    let (p, stone) = (PAVEMENT, by_night(0xFF8A_8A90));
    // A ring around the plots, not a slab under them: what the plots cover
    // is never drawn twice.
    let (a, b) = (-p, plots + p);
    rect(t, cam, (x0 + a, z0 + a), (x0 + b, z0), KERB, stone);
    rect(t, cam, (x0 + a, z0 + plots), (x0 + b, z0 + b), KERB, stone);
    rect(t, cam, (x0 + a, z0), (x0, z0 + plots), KERB, stone);
    rect(t, cam, (x0 + plots, z0), (x0 + b, z0 + plots), KERB, stone);
    let mid = plots + road / 2;
    let paint = by_night(LANE);
    let mut at = 0;
    while at < plots + road {
        let (a, b) = (at, (at + DASH).min(plots + road));
        rect(t, cam, (x0 + a, z0 + mid - 24), (x0 + b, z0 + mid + 24), 2, paint);
        rect(t, cam, (x0 + mid - 24, z0 + a), (x0 + mid + 24, z0 + b), 2, paint);
        at += DASH + GAP;
    }
}
