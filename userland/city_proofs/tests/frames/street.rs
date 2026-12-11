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
//! The fixture seen from the street: the owner standing by the town hall
//! and among the towers, at the sizes the city window opens at.

use city_proofs::{replay, TERMINAL16};
use nonos_city::street::stride::{blocked, start, step};
use nonos_city::street::walk::spot;
use nonos_city::street::{plot_centre, render_street, trig::v3, Walker, TILE};
use nonos_city::world::layout::HALL_BLOCK;
use nonos_city::Frame;

use super::png;

fn shot(name: &str, w: Walker, width: u32, height: u32) -> Vec<u32> {
    let city = replay(TERMINAL16);
    let mut px = vec![0u32; (width * height) as usize];
    let mut depth = vec![0u32; px.len()];
    let mut f = Frame::new(&mut px, width as usize, width, height).expect("a frame that fits");
    render_street(&city, city.t_ms, &w, &mut f, &mut depth);
    png::save(name, &px, width);
    px
}

#[test]
fn the_street_by_the_hall_and_among_the_towers() {
    let hall = plot_centre(HALL_BLOCK, (3, 3));
    let city = replay(TERMINAL16);
    let door = spot(&city, city.agents[0].building, city.agents[0].id);
    let views = [
        ("street_start", start()),
        ("street_hall", Walker { at: hall.plus(v3(0, 0, -4 * TILE)), yaw: 0 }),
        ("street_avenue", step(&city, start(), 0, 1024)),
        ("street_back", step(&city, start(), 0, -1024)),
        ("street_agents", Walker { at: door.plus(v3(450, 0, 450)), yaw: 2048 }),
    ];
    for (name, w) in views {
        assert!(!blocked(&city, w.at), "{name} stands in the open");
        let px = shot(&format!("{name}_1280x720"), w, 1280, 720);
        assert!(px.iter().any(|&p| p != px[0]), "{name} draws something");
    }
}
