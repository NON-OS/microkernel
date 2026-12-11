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
//! Name tags: an agent in front of the owner is tagged over its head, one
//! behind the camera is not, and one hidden behind a tower is not either.

use nonos_city::street::trig::{v3, TURN};
use nonos_city::street::walk::spot;
use nonos_city::street::{building_base, camera, render_street, tags, Walker};
use nonos_city::{City, Frame};
use nonos_eventlog::*;

const NOW: u64 = 10_000;

fn city() -> City {
    let mut c = City::new();
    let path = "src/a.rs";
    c.apply_event(
        1,
        &Event::Edit(Edit { task: 1, agent: 0, added: 900, removed: 0, size: 9, path }),
    );
    c
}

fn tagged(c: &City, owner: Walker) -> usize {
    let (w, h) = (320u32, 180u32);
    let mut px = vec![0u32; (w * h) as usize];
    let mut depth = vec![0u32; px.len()];
    let mut f = Frame::new(&mut px, w as usize, w, h).expect("a frame");
    render_street(c, NOW, &owner, &mut f, &mut depth);
    let cam = camera(c, &owner, w as i32, h as i32);
    tags(c, &cam, NOW, &depth, w as i32).len()
}

#[test]
fn an_agent_in_sight_is_tagged_and_one_behind_is_not() {
    let c = city();
    let door = spot(&c, Some(0), 0);
    let facing = Walker::new(door.plus(v3(300, 0, 2600)), TURN / 2);
    assert_eq!(tagged(&c, facing), 1);
    let away = Walker::new(facing.at, 0);
    assert_eq!(tagged(&c, away), 0);
}

#[test]
fn no_name_shows_through_a_tower() {
    let c = city();
    let (at, half) = building_base(&c, 0);
    let beyond = Walker::new(at.plus(v3(0, 0, -half - 900)), 0);
    assert_eq!(tagged(&c, beyond), 0);
    let cam = camera(&c, &beyond, 320, 180);
    let open = vec![0u32; 320 * 180];
    assert_eq!(
        tags(&c, &cam, NOW, &open, 320).len(),
        1,
        "it is ahead, and only the tower hides it"
    );
}
