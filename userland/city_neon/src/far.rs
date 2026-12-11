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
//! Level of detail: a wall seen from two halves back or farther, where a
//! window is less than a pixel, drawn as its material and glass as one, and
//! still lit by everything its record says.

use super::building::{Spec, FLOOR};
use super::facade::{Spot, TESTED};
use super::gbuf::Texel;
use super::palette::*;
use super::style::Style;

/// A wall seen from far back: its material and glass as one, lit by the
/// floors its tests light, with its trim while an agent works.
pub fn far(s: &Spec, st: &Style, p: Spot) -> Texel {
    let edge = p.across == 0 || p.across == p.width - 1 || p.up == p.top - 1;
    if s.state.busy && edge {
        return Texel { albedo: MAGENTA, emit: ramp(MAGENTA).core };
    }
    let floor = p.up / FLOOR;
    let base = mix(st.wall, DUSK, 110);
    if floor < s.state.lit {
        return Texel { albedo: TESTED, emit: scale(TESTED, 150) };
    }
    if s.state.failing && floor >= s.state.lit {
        return Texel { albedo: base, emit: scale(ramp(RED).glow, 90) };
    }
    Texel { albedo: if edge { mix(base, MIST, 120) } else { base }, emit: 0 }
}
