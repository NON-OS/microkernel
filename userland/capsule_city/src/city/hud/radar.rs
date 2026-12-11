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
//! The radar in the street: a round map at the bottom left, over the time
//! slider, that turns with the owner so up is the way they face. Towers
//! show in the colour of their district, the hall, the plant and the harbour in
//! theirs, every agent as a dot in its colour with the picked one ringed,
//! the owner as the arrow in the middle, and north on the rim.

use nonos_app_skeleton::PaintBuffer;
use nonos_city::render::frame::mix;
use nonos_city::render::material::of_block;
use nonos_city::render::palette::{agent, GOLD, PLANT_GLOW, WATER_GLINT};
use nonos_city::street::radar::{north, radar, Blip};
use nonos_city::street::Walker;
use nonos_city::City;

use super::slider;
use super::style::*;

/// The radar width and height.
pub const SIZE: u32 = 176;

pub fn paint(fb: &mut PaintBuffer, city: &City, owner: &Walker, now: u64, picked: usize) {
    let r = SIZE / 2;
    let Some(top) = fb.height.checked_sub(MARGIN + slider::HEIGHT + 22 + 12 + SIZE) else { return };
    let (cx, cy) = (MARGIN + r, top + r);
    fb.circle(cx, cy, r, GLASS);
    fb.ring(cx, cy, r, 1, EDGE);
    fb.ring(cx, cy, r / 2, 1, 0x30A0_B8FF);
    let at = |d: i32, e: i32| ((cx as i32 + d) as u32, (cy as i32 + e) as u32);
    for d in radar(city, owner, now, r as i32 - 8) {
        let (x, y) = at(d.x, d.y);
        match d.blip {
            Blip::Tower { block } => {
                let c = mix(of_block(block).wall, 0xFFFF_FFFF, 40);
                fb.blend_rect(x - 1, y - 1, 3, 3, (c & 0x00FF_FFFF) | 0xC000_0000);
            }
            Blip::Hall => fb.fill_round(x - 5, y - 5, 10, 10, 3, GOLD),
            Blip::Plant => fb.fill_round(x - 5, y - 5, 10, 10, 3, PLANT_GLOW),
            Blip::Harbour => fb.fill_round(x - 5, y - 5, 10, 10, 3, WATER_GLINT),
            Blip::Agent { index } => {
                if index == picked {
                    fb.ring(x, y, 7, 2, INK);
                }
                fb.circle(x, y, 4, agent(city.agents[index].id));
            }
        }
    }
    for i in 0..11 {
        let w = 1 + i;
        fb.fill_rect(cx - w / 2, cy - 6 + i, w, 1, INK);
    }
    let (nx, ny) = north(owner, r as i32 - 12);
    fb.text_ttf(cx as i32 + nx - 4, cy as i32 + ny - 7, "N", ACCENT, SMALL);
}
