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
//! The people of the street: agents walk the road grid from file to file, take
//! WALK_MS to get there and work at the door after; and a street frame is
//! the same every time it is drawn from the same records.

use nonos_city::street::trig::v3;
use nonos_city::street::walk::{route, spot};
use nonos_city::street::{render_street, where_is, Pose, Walker, TILE, WALK_MS};
use nonos_city::{City, Frame};
use nonos_eventlog::*;

fn edit(t: u64, c: &mut City, agent: u16, path: &str) {
    c.apply_event(t, &Event::Edit(Edit { task: 1, agent, added: 9, removed: 0, size: 9, path }));
}

fn on_road(w: i64) -> bool {
    (w - 7 * TILE - TILE / 2).rem_euclid(8 * TILE) == 0
}

#[test]
fn a_route_turns_only_at_right_angles_and_runs_along_roads() {
    let (a, b) = (v3(3 * TILE + 90, 0, 2 * TILE + 40), v3(-20 * TILE + 7, 0, 41 * TILE - 3));
    let path = route(a, b);
    assert_eq!((path[0], path[5]), (a, b));
    for w in path.windows(2) {
        assert!(w[0].x == w[1].x || w[0].z == w[1].z, "no diagonal step");
    }
    assert!(on_road(path[1].z) && on_road(path[2].z), "along an east-west road");
    assert!(on_road(path[2].x) && on_road(path[3].x), "along a north-south road");
    assert!(on_road(path[3].z) && on_road(path[4].z));
}

#[test]
fn an_agent_walks_to_its_new_file_then_works_there() {
    let mut c = City::new();
    edit(1_000, &mut c, 0, "src/a.rs");
    edit(20_000, &mut c, 0, "src/b.rs");
    let a = &c.agents[0];
    let (from, to) = (spot(&c, Some(0), 0), spot(&c, Some(1), 0));
    let (start, _, pose) = where_is(&c, a, 20_000);
    assert_eq!((start, pose), (from, Pose::Walking));
    let (mid, _, pose) = where_is(&c, a, 20_000 + WALK_MS / 2);
    assert_eq!(pose, Pose::Walking);
    assert!(mid != from && mid != to);
    let (end, _, pose) = where_is(&c, a, 20_000 + WALK_MS);
    assert_eq!((end, pose), (to, Pose::Working));
    edit(20_100, &mut c, 0, "src/b.rs");
    assert_eq!(c.agents[0].moved_ms, 20_000, "staying at a file is not a new walk");
}

fn draw(c: &City, owner: &Walker) -> Vec<u32> {
    let mut px = vec![0u32; 320 * 180];
    let mut depth = vec![0u32; px.len()];
    let mut f = Frame::new(&mut px, 320, 320, 180).expect("a frame");
    render_street(c, 10_000, owner, &mut f, &mut depth);
    px
}

#[test]
fn a_street_frame_is_the_same_each_time_and_shows_who_is_there() {
    let mut c = City::new();
    edit(1_000, &mut c, 0, "src/a.rs");
    let at = spot(&c, Some(0), 0);
    let owner = Walker { at: at.plus(v3(700, 0, 2400)), yaw: 2048 };
    let seen = draw(&c, &owner);
    assert!(seen == draw(&c, &owner), "drawn twice, the same");
    let mut empty = City::new();
    edit(1_000, &mut empty, 0, "src/a.rs");
    empty.agents.clear();
    let without = draw(&empty, &owner);
    let differ = seen.iter().zip(&without).filter(|(a, b)| a != b).count();
    assert!(differ > 50, "the agent at its door is drawn: {differ} pixels");
}
