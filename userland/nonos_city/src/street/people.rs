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
//! Everyone in the street: the owner and every agent in sight where the
//! records put them, each grounded by a soft shadow, and over each agent a
//! marker in its colour that turns and bobs, so an agent can be picked out
//! down a whole avenue.

use super::avatar::{self, Person, Pose, HEIGHT};
use super::camera::Camera;
use super::draw::{obox, OBox};
use super::glow::{project_glow, shadow};
use super::rig::{Walker, OWNER};
use super::surface::Flat;
use super::target::Target;
use super::trig::{sin, v3, ONE, TURN, V3};
use super::walk::where_is;
use crate::render::palette::agent;
use crate::world::City;
use nonos_eventlog::Role;

use alloc::vec::Vec;

/// How long a marker takes to turn once, and how high it floats.
const SPIN_MS: u64 = 2400;
const FLOAT: i64 = 110;

/// How near the camera may come before the body of the owner is left out
/// and the view is theirs.
pub const OWN_EYES: i64 = 260;

/// Every agent `seen` keeps, as they stand at `now`, after the owner
/// unless the camera stands inside their reach.
pub fn everyone(
    city: &City,
    owner: &Walker,
    cam: &Camera,
    now: u64,
    seen: impl Fn(V3) -> bool,
) -> Vec<Person> {
    let pose = if owner.moving { Pose::Walking } else { Pose::Standing };
    let (at, yaw) = (owner.at, owner.yaw);
    let me = Person { at, yaw, colour: OWNER, builder: false, pose, seed: 7, marked: false };
    let d = owner.at.minus(cam.eye);
    let mut all = Vec::new();
    if d.x.abs() + d.z.abs() > OWN_EYES {
        all.push(me);
    }
    for a in &city.agents {
        let (at, yaw, pose) = where_is(city, a, now);
        if seen(at) {
            let builder = a.role == Role::Builder;
            let (colour, seed) = (agent(a.id), a.id as u32);
            all.push(Person { at, yaw, colour, builder, pose, seed, marked: true });
        }
    }
    all
}

/// Their shadows, then their bodies, then over every agent its marker.
pub fn draw(t: &mut Target, cam: &Camera, people: &[Person], now: u64) {
    for p in people {
        shadow(t, cam, p.at, 150, 150);
    }
    for p in people {
        avatar::draw(t, cam, p, now);
    }
    let spin = ((now % SPIN_MS) * TURN as u64 / SPIN_MS) as i32;
    for p in people.iter().filter(|p| p.marked) {
        let bob = sin(spin * 2) * 18 / ONE;
        let base = p.at.plus(v3(0, HEIGHT + FLOAT + bob, 0));
        let gem = Flat(p.colour);
        let b = OBox { base, hx: 15, hz: 15, h: 30, yaw: spin };
        obox(t, cam, &b, [&gem, &gem, &gem, &gem], &gem);
    }
}

/// The light about the marker of every agent, drawn once everything solid is.
pub fn glows(t: &mut Target, cam: &Camera, people: &[Person]) {
    for p in people.iter().filter(|p| p.marked) {
        project_glow(t, cam, p.at.plus(v3(0, HEIGHT + FLOAT + 15, 0)), 110, p.colour, 150);
    }
}
