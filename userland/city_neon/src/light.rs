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
//! The light pass (art bible, section 3): each surface lit by the faint
//! sky as its face is turned, by the neon near it, and by its own glow;
//! the wet street adding what it mirrors; then fog by distance and haze by
//! height, and the bloom laid over all. The sky is the ramp of the night.

use super::bloom::Bloom;
use super::gbuf::{kind, Gbuf};
use super::palette::*;

/// The sky light each kind of face takes, of 256.
fn facing(k: u8) -> u32 {
    match k {
        kind::TOP => 256,
        kind::LEFT => 170,
        kind::RIGHT => 110,
        kind::WALK => 190,
        _ => 150,
    }
}

/// Lights `g` into `out`, with the street mirrored light `wet`.
pub fn compose(g: &Gbuf, b: &Bloom, wet: &[u32], out: &mut [u32]) {
    let (dmin, dmax) = g
        .depth
        .iter()
        // Neither empty pixels nor plates, which stand over everything.
        .filter(|&&d| d > i32::MIN && d < i32::MAX)
        .fold((i32::MAX, i32::MIN), |(a, z), &d| (a.min(d), z.max(d)));
    let span = (dmax - dmin).max(1) as i64;
    let (mut tight, mut wide) = (alloc::vec::Vec::new(), alloc::vec::Vec::new());
    for y in 0..g.h {
        // Both halos for the whole row at once (Layer::row), each read
        // once a pixel.
        b.tight.row(y, 2, g.w, &mut tight);
        b.wide.row(y, 4, g.w, &mut wide);
        for x in 0..g.w {
            let i = y * g.w + x;
            let k = g.kind[i];
            let mut c = if k == kind::SKY {
                // The night overhead, and low down the light of the city
                // thrown back by the haze.
                let t = (y * 256 / g.h) as u32;
                add(mix(VOID, DUSK, t * 200 / 256), scale(mix(MAGENTA, AMBER, 110), t * t / 2600))
            } else {
                let a = g.albedo[i];
                let spill = wide[x];
                let spill = add(add(spill, spill), spill);
                let mut c = add(scale(a, facing(k)), lit(add(a, scale(MIST, 40)), spill));
                c = add(c, g.emit[i]);
                if k == kind::STREET || k == kind::WALK {
                    c = add(c, if k == kind::STREET { wet[i] } else { scale(wet[i], 90) });
                }
                let far = ((dmax as i64 - g.depth[i] as i64).max(0) * 170 / span) as u32;
                let low = (60 - g.lift[i].clamp(0, 60) as u32) * 60 / 60;
                mix(mix(c, DUSK, far), NIGHT, low / 2)
            };
            c = add(c, add(scale(tight[x], 330), scale(wide[x], 260)));
            out[i] = 0xFF00_0000 | c;
        }
    }
}
