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
//! The street of the fixture in pixel art, as Street draws it: three screen
//! pixels to a street pixel at 1280x720, from the square of the hall, among the
//! towers, and behind an agent on its way to its next file.

use city_proofs::{replay, TERMINAL16};
use city_scene::{Owner, Scene};
use nonos_city::City;

use super::png;

/// Screen pixels to a street pixel.
const K: usize = 3;

pub fn shot(city: &City, now: u64, owner: &Owner, (w, h): (usize, usize)) -> (Vec<u32>, Scene) {
    let mut scene = Scene::new();
    assert!(scene.art.broken.is_empty(), "art that did not decode: {:?}", scene.art.broken);
    let (sw, sh) = (w / K, h / K);
    scene.render(city, now, owner, sw, sh);
    let mut px = vec![0xFF00_0000u32; w * h];
    let at = ((w - sw * K) / 2, (h - sh * K) / 2);
    scene.canvas.present(&mut px, w, (w, h), at, K);
    (px, scene)
}

#[test]
fn the_street_from_the_square_among_the_towers_and_behind_a_runner() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let start = Owner::new();
    let (px, scene) = shot(&city, city.t_ms, &start, (1280, 720));
    png::save("scene_square_1280x720", &px, 1280);
    let door = scene.street.doors[city.agents[3].building.expect("at work")];
    let tower = Owner { x: (door - 90) * 16, ..start };
    let (px, _) = shot(&city, city.t_ms, &tower, (1280, 720));
    png::save("scene_towers_1280x720", &px, 1280);
    let i = (0..city.agents.len()).max_by_key(|&i| city.agents[i].moved_ms).expect("agents");
    let now = city.agents[i].moved_ms + 300;
    let (_, scene) = shot(&city, now, &start, (1280, 720));
    let f = scene.figures[i];
    assert!(f.running, "the last agent sent on is running");
    let behind =
        Owner { x: (f.x - if f.west { -60 } else { 60 }) * 16, west: f.west, moving: true };
    let (px, _) = shot(&city, now, &behind, (1280, 720));
    png::save("scene_running_1280x720", &px, 1280);
}
