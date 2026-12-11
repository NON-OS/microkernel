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
//! A person in the street: legs, hips, a torso in their colour, arms, a
//! head and, for a builder, a hard hat; for a planner, a cap. Walking swings
//! the limbs with the stride; working at a wall swings the arms alone.

use super::camera::Camera;
use super::draw::{obox, OBox};
use super::raster::Surface;
use super::surface::Flat;
use super::target::Target;
use super::trig::{cos, sin, v3, ONE, TURN, V3};
use crate::render::frame::mix;
use crate::render::light::{face, LEFT, RIGHT, ROOF};

/// A person height in world units, and the length of their stride.
pub const HEIGHT: i64 = 370;
pub const STRIDE_MS: u64 = 700;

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
}

fn part(t: &mut Target, cam: &Camera, b: OBox, c: u32) {
    let (l, r, top) = (Flat(face(c, LEFT)), Flat(face(c, RIGHT)), Flat(face(c, ROOF)));
    let walls: [&dyn Surface; 4] = [&r, &l, &l, &r];
    obox(t, cam, &b, walls, &top);
}

/// Draws `p` at `now`: the swing of its limbs is a function of the clock.
pub fn draw(t: &mut Target, cam: &Camera, p: &Person, now: u64) {
    let phase = (now % STRIDE_MS) as i64 * TURN as i64 / STRIDE_MS as i64;
    let swing = match p.pose {
        Pose::Walking => sin(phase as i32) * 60 / ONE,
        Pose::Working | Pose::Standing => 0,
    };
    let arm = match p.pose {
        Pose::Working => (sin(phase as i32 * 2) * 50 / ONE).abs(),
        _ => swing,
    };
    let (s, c) = (sin(p.yaw), cos(p.yaw));
    // A point `side` to the right and `fwd` ahead of the feet of the person.
    let at = |side: i64, fwd: i64, up: i64| {
        p.at.plus(v3((fwd * s - side * c) / ONE, up, (fwd * c + side * s) / ONE))
    };
    let piece = |base: V3, hx, hz, h| OBox { base, hx, hz, h, yaw: p.yaw };
    let skin = 0xFFD8_B090;
    let trousers = mix(p.colour, 0xFF10_1420, 170);
    part(t, cam, piece(at(-28, swing, 0), 22, 26, 170), trousers);
    part(t, cam, piece(at(28, -swing, 0), 22, 26, 170), trousers);
    part(t, cam, piece(at(0, 0, 170), 62, 34, 130), p.colour);
    part(t, cam, piece(at(-78, -arm, 160), 16, 18, 130), mix(p.colour, 0xFF00_0000, 40));
    part(t, cam, piece(at(78, arm, 160), 16, 18, 130), mix(p.colour, 0xFF00_0000, 40));
    part(t, cam, piece(at(0, 0, 300), 30, 30, 56), skin);
    let hat = if p.builder { 0xFFF2_C230 } else { mix(p.colour, 0xFFFF_FFFF, 90) };
    let brim = if p.builder { 40 } else { 34 };
    part(t, cam, piece(at(0, 6, 352), brim, brim, 20), hat);
}
