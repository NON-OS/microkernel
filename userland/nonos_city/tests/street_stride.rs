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
//! The owner on foot: they start in the open, never step into a tower, and
//! the camera behind them comes in where a wall would cut it off.

use nonos_city::street::scene::BACK;
use nonos_city::street::stride::{blocked, boom, start, step};
use nonos_city::street::trig::{v3, TURN};
use nonos_city::street::walk::spot;
use nonos_city::street::{building_base, Walker};
use nonos_city::City;
use nonos_eventlog::*;

fn city() -> City {
    let mut c = City::new();
    let path = "src/a.rs";
    c.apply_event(
        1,
        &Event::Edit(Edit { task: 1, agent: 0, added: 900, removed: 0, size: 9, path }),
    );
    c
}

#[test]
fn the_owner_starts_in_the_open_with_the_camera_fully_out() {
    let c = city();
    assert!(!blocked(&c, start().at));
    assert_eq!(boom(&c, &start(), BACK), BACK);
}

#[test]
fn walking_at_a_tower_stops_at_its_wall_and_never_enters() {
    let c = city();
    let (at, half) = building_base(&c, 0);
    let mut w = Walker { at: spot(&c, Some(0), 0), yaw: TURN / 2 };
    for _ in 0..40 {
        w = step(&c, w, 100, 0);
        assert!(!blocked(&c, w.at));
    }
    assert!(w.at.z - at.z > half, "still outside the south wall");
    assert!(w.at.z - at.z < half + 400, "but up against it");
    let back = step(&c, w, -300, 0);
    assert_eq!(back.at.z, w.at.z + 300, "and free to walk away");
}

#[test]
fn with_a_wall_behind_the_camera_comes_in() {
    let c = city();
    let door = spot(&c, Some(0), 0);
    let facing_out = Walker { at: door.plus(v3(0, 0, 200)), yaw: 0 };
    assert!(boom(&c, &facing_out, BACK) < 600);
    let facing_in = Walker { at: door.plus(v3(0, 0, 200)), yaw: TURN / 2 };
    assert_eq!(boom(&c, &facing_in, BACK), BACK);
}
