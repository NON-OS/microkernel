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

//! The edges of Street: the user's first stand, an agent at exactly two
//! strides, a run that has just ended, how agents at a door stand and face,
//! the tower a small file gets from the kinds there are, and the canvas a
//! new picture size takes.

use city_scene::people::{agents, within_reach, Owner, QUICKEST_MS, REACH, RUN, START};
use city_scene::scene::Scene;
use city_scene::street::lay;
use nonos_city::City;
use nonos_eventlog::*;

fn edit(c: &mut City, t: u64, agent: u16, path: &str) {
    c.apply_event(t, &Event::Edit(Edit { task: 1, agent, added: 9, removed: 0, size: 9, path }));
}

fn city() -> City {
    let mut c = City::new();
    edit(&mut c, 1, 0, "src/a.rs");
    edit(&mut c, 2, 1, "lib/b.rs");
    edit(&mut c, 3, 0, "src/c.rs");
    c
}

#[test]
fn the_user_first_stands_still_on_the_square_facing_the_city() {
    assert_eq!(Owner::new(), Owner { x: START, west: false, moving: false });
}

#[test]
fn an_agent_two_strides_away_is_in_reach() {
    let c = city();
    let s = lay(&c, &[40, 60, 80], &[0, 1, 2]);
    let figs = agents(&c, &s, 100_000);
    let at = Owner { x: (figs[1].x + REACH) * 16, ..Owner::new() };
    assert_eq!(within_reach(&figs, &at), Some(1));
}

#[test]
fn a_run_that_has_just_ended_stands_at_the_door() {
    let c = city();
    let s = lay(&c, &[40, 60, 80], &[0, 1, 2]);
    let (from, to) = (s.spot(Some(0), 0), s.spot(Some(2), 0));
    let took = ((to - from).abs() * 1000 / RUN).max(QUICKEST_MS) as u64;
    let done = agents(&c, &s, 3 + took)[0];
    assert_eq!((done.x, done.running), (to, false));
}

#[test]
fn agents_at_a_door_stand_apart_and_face_by_their_number() {
    let s = lay(&city(), &[40, 60, 80], &[0, 1, 2]);
    let door = s.doors[0];
    let spots: Vec<i64> = (0..3).map(|id| s.spot(Some(0), id)).collect();
    assert_eq!(spots, [door - 10, door, door + 10]);
    let figs = agents(&city(), &s, 100_000);
    assert_eq!((figs[0].west, figs[1].west), (false, true), "agent 0 east, agent 1 west");
}

#[test]
fn a_small_file_takes_a_tower_of_the_shortest_third() {
    let c = city();
    let s = lay(&c, &[40, 60, 80], &[2, 1, 0]);
    assert!(s.towers.iter().all(|t| t.kind == 2), "by height, kind 2 is the shortest here");
    let one = lay(&c, &[40], &[0]);
    assert!(one.towers.iter().all(|t| t.kind == 0), "one kind: every tower is it");
}

#[test]
fn a_new_picture_size_takes_a_canvas_of_its_size() {
    let c = city();
    let mut scene = Scene::new();
    scene.render(&c, 100_000, &Owner::new(), 200, 120);
    scene.render(&c, 100_000, &Owner::new(), 320, 120);
    assert_eq!((scene.canvas.w, scene.canvas.h), (320, 120), "wider only");
    scene.render(&c, 100_000, &Owner::new(), 320, 180);
    assert_eq!((scene.canvas.w, scene.canvas.h), (320, 180), "taller only");
}

#[test]
fn small_files_vary_over_the_shortest_third_of_six_kinds() {
    let mut c = City::new();
    for (t, path) in ["a/1.rs", "a/2.rs", "a/3.rs", "a/4.rs", "a/5.rs", "a/6.rs"].iter().enumerate()
    {
        edit(&mut c, t as u64 + 1, 0, path);
    }
    let s = lay(&c, &[40; 6], &[5, 4, 3, 2, 1, 0]);
    let kinds: std::collections::BTreeSet<usize> = s.towers.iter().map(|t| t.kind).collect();
    assert!(kinds.iter().all(|k| [5, 4].contains(k)), "only the shortest third: {kinds:?}");
    assert_eq!(kinds.len(), 2, "and not one tower over and over");
}
