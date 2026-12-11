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

/// Light from a window lit by passing tests, and from one where an agent
/// works.
pub const TESTED: u32 = mix(LAMP, CYAN, 120);
pub const WORKED: u32 = LAMP;

pub fn wall(s: &Spec, st: &Style, p: Spot) -> Texel {
    if let Some(t) = p.front.then(|| super::sign::sign(s, p)).flatten() {
        return t;
    }
    if p.out >= 2 {
        return super::far::far(s, st, p);
    }
    let (floor, row) = (p.up / FLOOR, p.up % FLOOR);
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
    if stained && s.age > 0 {
        base = mix(
            base,
            VOID,
            (s.age / 3).min(90) * (p.top - p.up).max(0) as u32 / p.top.max(1) as u32,
        );
    }
    if p.up < 6 {
        base = mix(base, VOID, (6 - p.up) as u32 * 26);
    }
    // The corner the two fronts share, and the top edge of each tier, catch
    // the sky light, so a silhouette reads in the dark.
    if p.across == p.width - 1 || p.up == p.top - 1 {
        base = mix(base, MIST, 150);
    }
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
    if !window {
        return Texel { albedo: base, emit: 0 };
    }
    if st.curtain && (col == 0 || row == 1 + wh) {
        return Texel { albedo: mix(MIST, base, 120), emit: 0 };
    }
    let cell = scramble(s.seed, (p.across / st.pitch) as u32, floor as u32);
    let worked = s.state.busy && floor == (s.seed >> 5) as i64 % s.state.risen.max(1);
    let light = if worked {
        WORKED
    } else if floor < s.state.lit && !cell.is_multiple_of(7) {
        TESTED
    } else if s.state.failing && floor >= s.state.lit && cell.is_multiple_of(3) {
        ramp(RED).glow
    } else if cell % 256 < s.state.warm * 3 / 5
        && !(cell.is_multiple_of(19) && (s.state.tick + cell).is_multiple_of(7))
    {
        // Rooms still lit from recent work, warm, some a little cooler.
        mix(WORKED, INK, cell % 90)
    } else {
        // Dark glass holds a little of the sky, brightest at the top of the pane.
        let sky = mix(DUSK, STEEL, (2 + wh - row).max(0) as u32 * 70 + cell % 40);
        return Texel { albedo: sky, emit: 0 };
    };
    Texel { albedo: light, emit: scale(light, 200 + cell % 56) }
}
