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

/// The nearest and farthest depth in `g`, which the fog is measured
/// between: neither empty pixels nor plates, which stand over everything.
pub fn depths(g: &Gbuf) -> (i32, i32) {
    g.depth
        .iter()
        .filter(|&&d| d > i32::MIN && d < i32::MAX)
        .fold((i32::MAX, i32::MIN), |(a, z), &d| (a.min(d), z.max(d)))
}

/// Lights `g` into `out`, with the street mirrored light `wet`.
pub fn compose(g: &Gbuf, b: &Bloom, wet: &[u32], out: &mut [u32]) {
    compose_some(g, b, wet, out, depths(g), &alloc::vec![true; g.w * g.h]);
}

/// Lights the pixels of `g` that `dirty` names into `out`, the fog measured
/// between `depths` (`depths(g)`): each pixel reads only its own pixel of
/// `g` and `wet` and the bloom at it, so a pixel lit alone is the pixel lit
/// with the rest.
pub fn compose_some(
    g: &Gbuf,
    b: &Bloom,
    wet: &[u32],
    out: &mut [u32],
    (dmin, dmax): (i32, i32),
    dirty: &[bool],
) {
    let span = (dmax - dmin).max(1) as i64;
    let (mut tight, mut wide) = (alloc::vec::Vec::new(), alloc::vec::Vec::new());
    for y in 0..g.h {
        // Both halos once a run of the dirty pixels of the row (dirty_runs.rs),
        // each read once a pixel.
        for (lo, hi) in
            super::dirty_runs::runs(&dirty[y * g.w..(y + 1) * g.w], super::dirty_runs::GAP)
        {
            b.tight.row_span(y, 2, (lo, hi), &mut tight);
            b.wide.row_span(y, 4, (lo, hi), &mut wide);
            for x in (lo..hi).filter(|&x| dirty[y * g.w + x]) {
                let i = y * g.w + x;
                let k = g.kind[i];
                let mut c = if k == kind::SKY {
                    // The night overhead, and low down the light of the city
                    // thrown back by the haze.
                    let t = (y * 256 / g.h) as u32;
                    add(
                        mix(VOID, DUSK, t * 200 / 256),
                        scale(mix(MAGENTA, AMBER, 110), t * t / 2600),
                    )
                } else {
                    let a = g.albedo[i];
                    let spill = wide[x - lo];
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
                c = add(c, add(scale(tight[x - lo], 330), scale(wide[x - lo], 260)));
                out[i] = 0xFF00_0000 | c;
            }
        }
    }
}
