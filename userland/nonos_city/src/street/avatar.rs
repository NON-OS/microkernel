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
//! A person in the street: shoes, legs, a belt, a torso in their colour
//! (a builder vest, a planner jacket), arms ending in hands, a neck and
//! a head with a face, and hair or the hard hat of a builder. Walking swings
//! legs and arms against each other with the stride; working at a wall
//! moves the hands alone.

use super::camera::Camera;
use super::draw::{obox, OBox};
use super::features::{Face, Hair, Torso};
use super::figure::{hair, light, skin, Shaded};
use super::raster::Surface;
use super::surface::Flat;
use super::target::Target;
use super::trig::{cos, sin, v3, ONE, TURN, V3};
use crate::render::frame::mix;

/// A person height in world units, and the length of their stride.
pub const HEIGHT: i64 = 370;
pub const STRIDE_MS: u64 = 700;

const SHOES: u32 = 0xFF18_1A20;
const HAT: u32 = 0xFFF2_C230;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pose {
    Standing,
    Walking,
    Working,
}

pub struct Person {
    pub at: V3,
    pub yaw: i32,
    pub colour: u32,
    pub builder: bool,
    pub pose: Pose,
    /// Chooses their skin and hair.
    pub seed: u32,
    /// Whether a marker floats over them: every agent, not the owner.
    pub marked: bool,
}

/// A box of the body, each face lit as it is turned.
fn part(t: &mut Target, cam: &Camera, b: OBox, faces: [&dyn Surface; 4], top: &dyn Surface) {
    let lit: [Shaded; 4] = core::array::from_fn(|f| Shaded(faces[f], light(f, b.yaw)));
    obox(t, cam, &b, [&lit[0], &lit[1], &lit[2], &lit[3]], top);
}

fn plain(t: &mut Target, cam: &Camera, b: OBox, c: u32) {
    let f = Flat(c);
    part(t, cam, b, [&f, &f, &f, &f], &f);
}

/// Draws `p` at `now`: the swing of its limbs is a function of the clock.
pub fn draw(t: &mut Target, cam: &Camera, p: &Person, now: u64) {
    let phase = ((now % STRIDE_MS) as i64 * TURN as i64 / STRIDE_MS as i64) as i32;
    let (swing, hands) = match p.pose {
        Pose::Walking => (sin(phase) * 64 / ONE, sin(phase) * 70 / ONE),
        Pose::Working => (0, 30 + (sin(phase * 2) * 26 / ONE).abs()),
        Pose::Standing => (0, 0),
    };
    let (s, c) = (sin(p.yaw), cos(p.yaw));
    // A point `side` to the right and `fwd` ahead of the feet of the person.
    let at = |side: i64, fwd: i64, up: i64| {
        p.at.plus(v3((fwd * s - side * c) / ONE, up, (fwd * c + side * s) / ONE))
    };
    let piece = |base: V3, hx, hz, h| OBox { base, hx, hz, h, yaw: p.yaw };
    let (skin, hair) = (skin(p.seed), hair(p.seed));
    let trousers = mix(p.colour, 0xFF10_1420, 180);
    for (side, fwd) in [(-26, swing), (26, -swing)] {
        plain(t, cam, piece(at(side, fwd + 8, 0), 20, 32, 22), SHOES);
        plain(t, cam, piece(at(side, fwd, 22), 19, 22, 140), trousers);
    }
    plain(t, cam, piece(at(0, 0, 158), 50, 28, 24), mix(trousers, 0xFF00_0000, 60));
    let torso = |front| Torso { c: p.colour, w: 108, vest: p.builder, front };
    let (back, front) = (torso(false), torso(true));
    let top = Flat(p.colour);
    part(t, cam, piece(at(0, 0, 180), 54, 30, 112), [&back, &back, &front, &back], &top);
    let sleeve = mix(p.colour, 0xFF00_0000, 50);
    for (side, fwd) in [(-70, -hands), (70, hands)] {
        plain(t, cam, piece(at(side, fwd * 3 / 4, 180), 15, 17, 110), sleeve);
        plain(t, cam, piece(at(side, fwd, 156), 12, 13, 24), skin);
    }
    plain(t, cam, piece(at(0, 0, 292), 14, 14, 16), skin);
    let face = Face { skin, hair, w: 52, hat: p.builder };
    let round = Hair { skin, hair, from: 20 };
    let crown = Flat(if p.builder { HAT } else { hair });
    part(t, cam, piece(at(0, 2, 306), 26, 28, 58), [&round, &round, &face, &round], &crown);
    if p.builder {
        plain(t, cam, piece(at(0, 2, 352), 30, 32, 20), HAT);
        plain(t, cam, piece(at(0, 10, 352), 36, 40, 6), mix(HAT, 0xFF00_0000, 40));
    }
}
