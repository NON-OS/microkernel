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
//! A tower in tiers: a podium two floors high on the full footprint, a
//! shaft set back above it and, on the tallest, a crown set back again with
//! an aerial. Short buildings are a single block with a plant box on the
//! roof. Every tier shares one window grid, counted from the street.

use super::building::scramble;
use super::facade::{Blank, Facade, Pane};
use super::frame::{mix, Frame};
use super::light::{face, LEFT, RIGHT, ROOF};
use super::material::{Material, LIT};
use super::prism::{prism, Prism};

pub const PODIUM_FROM: i32 = 6;
pub const CROWN_FROM: i32 = 12;
pub const BEACON: u32 = 0xFFFF_3B30;

/// Which windows are lit: `of_256` of them, chosen by the building id.
pub struct Windows {
    pub id: u32,
    pub fp: i32,
    pub of_256: Option<u32>,
    pub light: u32,
    pub m: Material,
    /// The floors below this tier, so the grid runs on through the tiers.
    pub below: i32,
    pub tier_floors: i32,
    pub floors: i32,
}

impl Facade for Windows {
    fn floor_px(&self) -> i32 {
        self.fp
    }

    fn window(&self, right: bool, col: i32, floor: i32) -> Option<Pane> {
        let from_street = self.below + self.tier_floors - 1 - floor;
        let cell = col as u32 * 2 + right as u32;
        let roll = scramble(self.id, cell, from_street as u32);
        if self.of_256.is_some_and(|share| roll % 256 < share) {
            let warm = LIT[(roll >> 9) as usize % LIT.len()];
            let c = mix(warm, 0xFF00_0000, 256 - self.light.min(256));
            return Some(Pane { c, lit: true });
        }
        let up = (from_street * 256 / self.floors.max(1)) as u32;
        let c = mix(self.m.glass, self.m.sheen, up);
        Some(Pane { c: if right { mix(c, 0xFF00_0000, 60) } else { c }, lit: false })
    }
}

/// Draws the tower whose footprint middle is (cx, cy), half width `a`, of
/// `floors` floors `fp` pixels high, `shown` pixels of it risen so far.
pub fn tower(f: &mut Frame, (cx, cy, a): (i32, i32, i32), floors: i32, shown: i32, mut w: Windows) {
    let fp = w.fp.max(2);
    let tiers: [(i32, i32); 3] = if floors >= CROWN_FROM {
        [(2, a), (floors - 3, a * 82 / 100), (1, a * 58 / 100)]
    } else if floors >= PODIUM_FROM {
        [(2, a), (floors - 2, a * 82 / 100), (0, 0)]
    } else {
        [(floors, a), (0, 0), (0, 0)]
    };
    let m = w.m;
    let mut below = 0;
    for (n, ta) in tiers.into_iter().filter(|t| t.0 > 0) {
        let h = (n * fp).min(shown - below * fp);
        if h <= 0 {
            break;
        }
        let p = Prism {
            cx,
            cy: cy - below * fp,
            a: ta,
            h,
            top: face(m.roof, ROOF),
            left: face(m.wall, LEFT),
            right: face(m.wall, RIGHT),
        };
        w.below = below;
        w.tier_floors = n;
        prism(f, &p, &w);
        below += n;
    }
    if shown >= floors * fp {
        rooftop(f, (cx, cy - floors * fp, a), floors, fp, &m);
    }
}

/// An aerial with a red light on a crowned tower; a plant box otherwise.
fn rooftop(f: &mut Frame, (cx, roof, a): (i32, i32, i32), floors: i32, fp: i32, m: &Material) {
    if floors >= CROWN_FROM {
        let mast = fp * 3;
        f.vspan(cx, roof - mast, roof + a / 4, 0xFF9A_A0AC);
        f.glow(cx, roof - mast, (fp + 1).max(2), BEACON, 220, 256);
    } else if floors >= 3 && a >= 6 {
        let unit = Prism {
            cx: cx - a / 4,
            cy: roof - a / 8,
            a: a / 4,
            h: fp / 2 + 1,
            top: face(m.roof, 230),
            left: face(m.roof, LEFT),
            right: face(m.roof, RIGHT),
        };
        prism(f, &unit, &Blank);
    }
}
