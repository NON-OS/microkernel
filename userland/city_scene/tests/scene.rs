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
//! A whole frame: the camera keeps the owner in the middle and the ends on
//! screen, a frame is drawn the same from the same records, the agents are
//! in it, and only those in the picture are marked.

use city_scene::scene::camera;
use city_scene::{Owner, Scene};
use nonos_city::City;
use nonos_eventlog::*;

#[test]
fn the_camera_keeps_the_owner_in_the_middle_and_the_ends_on_screen() {
    assert_eq!(camera(500, 200, 2000), 400);
    assert_eq!(camera(30, 200, 2000), 0);
    assert_eq!(camera(1990, 200, 2000), 1800);
    assert_eq!(camera(50, 400, 100), -150, "a short street is centred");
}

fn city() -> City {
    let mut c = City::new();
    for (agent, path) in [(0u16, "src/a.rs"), (1, "src/b.rs"), (2, "net/c.rs")] {
        c.apply_event(
            1,
            &Event::Edit(Edit { task: 1, agent, added: 90, removed: 0, size: 9, path }),
        );
    }
    c
}

#[test]
fn a_frame_is_the_same_from_the_same_records_and_holds_its_agents() {
    let c = city();
    let mut a = Scene::new();
    let owner = Owner { x: a_door(&mut a, &c) * 16, ..Owner::new() };
    a.render(&c, 5_000, &owner, 320, 180);
    let mut b = Scene::new();
    b.render(&c, 5_000, &owner, 320, 180);
    assert!(a.canvas.px == b.canvas.px, "drawn twice, the same");
    let mut empty = c.clone();
    empty.agents.clear();
    let mut d = Scene::new();
    d.render(&empty, 5_000, &owner, 320, 180);
    assert!(a.canvas.px != d.canvas.px, "the agents are in the picture");
}

fn a_door(s: &mut Scene, c: &City) -> i64 {
    s.render(c, 0, &Owner::new(), 320, 180);
    s.street.doors[0]
}

#[test]
fn only_agents_in_the_picture_are_marked() {
    let c = city();
    let mut s = Scene::new();
    let door = a_door(&mut s, &c);
    s.render(&c, 5_000, &Owner { x: door * 16, ..Owner::new() }, 320, 180);
    let marks = s.marks();
    assert!(marks.iter().any(|&(_, _, i)| i == 0));
    assert!(marks.iter().all(|&(x, y, _)| (0..320).contains(&x) && (0..180).contains(&y)));
    s.render(&c, 5_000, &Owner::new(), 64, 180);
    assert!(s.marks().len() < marks.len(), "a narrow picture of the square holds fewer");
}
