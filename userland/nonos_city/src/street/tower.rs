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
//! The buildings of the street: every file a tower in tiers, as on the map
//! (podium, set-back shaft, crown), its walls in its district material
//! with windows lit by its task tests and its ground floor lit while an
//! agent works there, risen as far as the clock says.

use super::camera::Camera;
use super::draw::{obox, OBox};
use super::place::building_base;
use super::raster::Surface;
use super::surface::{by_night, Facade, Flat, FLOOR};
use super::target::Target;
use crate::render::building::{floors, RISE_MS};
use crate::render::light::{face, LEFT, RIGHT, ROOF};
use crate::render::material::{of_block, LIT};
use crate::world::City;

/// The tiers of a tower `n` floors tall: (floors, share of the footprint).
fn tiers(n: i64) -> [(i64, i64); 3] {
    match n {
        n if n >= 12 => [(2, 100), (n - 3, 82), (1, 58)],
        n if n >= 6 => [(2, 100), (n - 2, 82), (0, 0)],
        n => [(n, 100), (0, 0), (0, 0)],
    }
}

pub fn draw(t: &mut Target, cam: &Camera, city: &City, id: usize, now: u64, light: u32) {
    let b = &city.buildings[id];
    let (at, half) = building_base(city, id);
    let n = floors(b.lines) as i64;
    let risen = (now.saturating_sub(b.born_ms).min(RISE_MS) as i64 * n * FLOOR) / RISE_MS as i64;
    let m = of_block(city.districts[b.district].block);
    let task = city.tasks.get(&b.task).filter(|t| t.tested_ms.is_some());
    let share = task.map(|t| (t.passed * 256).checked_div(t.passed + t.failed).unwrap_or(0));
    let lit = crate::render::frame::mix(LIT[id % LIT.len()], 0xFF00_0000, 256 - light.min(256));
    let roof = Flat(by_night(face(m.roof, ROOF)));
    let busy = city.agents.iter().any(|a| a.building == Some(id) && !a.halted);
    let mut below = 0;
    for (k, (fl, share_of)) in tiers(n).into_iter().enumerate().filter(|(_, t)| t.0 > 0) {
        let h = (fl * FLOOR).min(risen - below * FLOOR);
        if h <= 0 {
            break;
        }
        let hx = half * share_of / 100;
        let base = at.plus(super::trig::v3(0, below * FLOOR, 0));
        let walls: [Facade; 4] = core::array::from_fn(|f| Facade {
            wall: by_night(face(m.wall, if f % 2 == 0 { LEFT } else { RIGHT })),
            glass: by_night(m.glass),
            lit,
            id: id as u32 * 3 + k as u32,
            face: f as u32,
            share,
            lobby: busy && k == 0,
        });
        let faces: [&dyn Surface; 4] = [&walls[0], &walls[1], &walls[2], &walls[3]];
        obox(t, cam, &OBox { base, hx, hz: hx, h, yaw: 0 }, faces, &roof);
        below += fl;
    }
}
