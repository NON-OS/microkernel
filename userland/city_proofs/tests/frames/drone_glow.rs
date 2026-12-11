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

//! A builder drone lamp lights only where the drone shows: behind a wall
//! nearer the eye it lights nothing, so whether the wall was drawn first or
//! after gives the same picture; in the open its glow is there.

use city_neon::drones::builders;
use city_neon::gbuf::Gbuf;
use city_neon::iso::View;

fn drones_over(wall: Option<i32>) -> Gbuf {
    let mut g = Gbuf::new(240, 160);
    if let Some(d) = wall {
        g.depth.iter_mut().for_each(|p| *p = d);
    }
    let view = View { ox: 120, oy: 80, out: 0 };
    for deco in (0..2000).step_by(125) {
        builders(&mut g, &view, (0, 0, 40), 32, deco);
    }
    g
}

#[test]
fn a_drone_behind_a_wall_lights_nothing() {
    let walled = drones_over(Some(i32::MAX));
    assert!(walled.emit.iter().all(|&e| e == 0), "a hidden drone's glow reached the wall");
    let open = drones_over(None);
    assert!(open.emit.iter().any(|&e| e != 0), "no drone lit the open frame");
}
