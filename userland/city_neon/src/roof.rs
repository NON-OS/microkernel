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
//! The roof of a building: a parapet round the top of each tier, and on the highest
//! the gear its identity gives it, air units, a water tank and an antenna
//! whose beacon says the state of its tests: cyan when they all pass, red
//! while they fail, dark until run.

use nonos_city::render::building::scramble;

use super::building::Spec;
use super::gbuf::{Gbuf, Texel};
use super::iso::View;
use super::palette::*;
use super::prism::{block, Block, Face};

/// A roof pixel `across` and `along` a tier top of side `w`.
pub fn roof(s: &Spec, roof: u32, (across, along): (i64, i64), w: i64) -> Texel {
    let edge = across == 0 || along == 0 || across == w - 1 || along == w - 1;
    let grain = scramble(s.seed, across as u32, along as u32 ^ 0x55) % 20;
    let albedo = if edge { mix(roof, MIST, 90) } else { mix(roof, VOID, 40 + grain) };
    Texel { albedo, emit: 0 }
}

fn metal(f: Face, a: i64, b: i64) -> Texel {
    let c = match f {
        Face::Top => mix(STEEL, MIST, 80),
        _ if b == 0 => mix(SLATE, VOID, 120),
        _ => mix(SLATE, STEEL, ((a * 37 + b * 11) % 5) as u32 * 30),
    };
    Texel { albedo: c, emit: 0 }
}

/// The gear on a top of side `w` with its corner at (u, v), `z` up.
pub fn gear(g: &mut Gbuf, view: &View, s: &Spec, (u, v, z): (i64, i64, i64), w: i64, now: u64) {
    let pick = |k: u32| scramble(s.seed, k, 3);
    if w >= 6 && pick(1) % 3 != 0 {
        for n in 0..(1 + pick(2) % 3) as i64 {
            let (au, av) = (
                u + 1 + n * 3 % (w - 3).max(1),
                v + 1 + (pick(4 + n as u32) % (w - 3).max(1) as u32) as i64,
            );
            let b = Block { u0: au, v0: av, u1: au + 2, v1: av + 2, z0: z, z1: z + 2 };
            block(g, view, b, &mut metal);
        }
    }
    if w >= 7 && pick(9) % 2 == 0 {
        let (tu, tv) = (u + w - 4, v + w - 4);
        let b = Block { u0: tu, v0: tv, u1: tu + 3, v1: tv + 3, z0: z, z1: z + 5 };
        block(g, view, b, &mut |f, a, c| metal(f, a, c + 1));
    }
    let tall = 6 + (pick(11) % 10) as i64 + s.floors / 3;
    let (au, av) = (u + w / 2, v + 1);
    let b = Block { u0: au, v0: av, u1: au + 1, v1: av + 1, z0: z, z1: z + tall };
    block(g, view, b, &mut |_, _, _| Texel { albedo: mix(SLATE, MIST, 60), emit: 0 });
    let beacon = match (s.state.failing, s.state.lit) {
        (true, _) => Some(RED),
        (false, l) if l >= s.floors => Some(CYAN),
        _ => None,
    };
    if let Some(c) = beacon {
        let on = !(now / 600 + s.seed as u64).is_multiple_of(3);
        let tip = view.at(au, av, z + tall);
        let t = Texel { albedo: c, emit: if on { ramp(c).hot } else { ramp(c).glow } };
        g.put(tip, super::iso::depth(au, av) + 1, super::gbuf::kind::TOP, (z + tall) as i16, t);
    }
}
