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
//! A wall pixel: the material of the style with its grain, slab lines between
//! floors, stains as a building ages and darkening toward its foot; its
//! windows dark glass, lit floor by floor from the foot by passing tests,
//! dim red where tests fail and warm where an agent works; and while an
//! agent works, a magenta trim at its corners and along the top of its tier.

use nonos_city::render::building::scramble;

use super::building::{Spec, FLOOR};
use super::gbuf::Texel;
use super::palette::*;
use super::style::Style;

/// Where on a wall a pixel is: `across` from the face left edge of
/// `width`, `up` above the street, and the top of its tier.
#[derive(Debug, Clone, Copy)]
pub struct Spot {
    pub across: i64,
    pub width: i64,
    pub up: i64,
    pub top: i64,
    /// Whether this is the left front, where the sign hangs.
    pub front: bool,
    /// How many halves back the view stands, for the detail it can show.
    pub out: u32,
}

pub use super::rooms::{TESTED, WORKED};

pub fn wall(s: &Spec, st: &Style, p: Spot) -> Texel {
    if let Some(t) = p.front.then(|| super::sign::sign(s, p)).flatten() {
        return t;
    }
    if p.out >= 2 {
        return super::far::far(s, st, p);
    }
    let (floor, row) = (p.up / FLOOR, p.up % FLOOR);
    let trim = p.across == 0 || p.across == p.width - 1 || p.up == p.top - 1;
    if s.state.busy && trim {
        return Texel { albedo: MAGENTA, emit: ramp(MAGENTA).core };
    }
    let (ww, wh) = st.window;
    let col = p.across % st.pitch;
    let window = row >= 2
        && row < 2 + wh
        && (st.curtain || (col >= 1 && col <= ww))
        && p.across > 0
        && p.across < p.width - 1;
    let frame = st.curtain && (col == 0 || row == 1 + wh);
    // A pane takes nothing of the wall around it, so it is settled before
    // the wall's grain, stains and ledges are worked out.
    if window && !frame {
        return pane(s, st, p, (floor, row));
    }
    let base = masonry(s, st, p, row);
    if !window {
        return Texel { albedo: base, emit: 0 };
    }
    Texel { albedo: mix(MIST, base, 120), emit: 0 }
}

/// The wall itself at the spot: its material, grain, ribs, ledges, stains, the
/// dark toward its foot and the light caught on its corner and top.
fn masonry(s: &Spec, st: &Style, p: Spot, row: i64) -> u32 {
    let grain = scramble(s.seed, p.across as u32, p.up as u32);
    // Each building value within the material of its style, so a street
    // of one style is not one colour.
    let own = mix(st.wall, MIST, s.seed % 70);
    let mut base = mix(own, VOID, (grain % 24) + 8);
    if st.ribs > 0 && p.across % st.ribs == 0 {
        base = mix(base, MIST, 50);
    }
    if row == 0 || (st.ledges && row == 1) {
        base = mix(base, if st.ledges { MIST } else { VOID }, 70);
    }
    let stained = scramble(s.seed, p.across as u32, 9).is_multiple_of(6);
    if stained && stain(s.age) > 0 {
        base = mix(base, VOID, stain(s.age) * (p.top - p.up).max(0) as u32 / p.top.max(1) as u32);
    }
    if p.up < 6 {
        base = mix(base, VOID, (6 - p.up) as u32 * 26);
    }
    // The corner the two fronts share, and the top edge of each tier, catch
    // the sky light, so a silhouette reads in the dark.
    if p.across == p.width - 1 || p.up == p.top - 1 {
        base = mix(base, MIST, 150);
    }
    base
}

/// A window pane: the light of the room behind it, or dark glass holding a
/// little of the sky, brightest at the top of the pane.
fn pane(s: &Spec, st: &Style, p: Spot, (floor, row): (i64, i64)) -> Texel {
    match super::rooms::room(s, floor, p.across / st.pitch, row) {
        Some((light, k)) => Texel { albedo: light, emit: scale(light, k) },
        None => {
            let wh = st.window.1;
            let g = scramble(s.seed, (p.across / st.pitch) as u32, floor as u32) % 40;
            Texel { albedo: mix(DUSK, STEEL, (2 + wh - row).max(0) as u32 * 70 + g), emit: 0 }
        }
    }
}

/// How far a weathered wall is stained, of 256, by the age of the building: in
/// seven steps of 15 up to 90, one every three minutes, so a building
/// look moves seldom as it ages (tower_kept.rs keeps it drawn between).
pub fn stain(age: u32) -> u32 {
    (age / 3).min(90) / 15 * 15
}
