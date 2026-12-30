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
//! The capsule heads-up display and timeline, mounted whole and painted over the
//! city as the capsule paints it: in each mode, with the legend, at the
//! sizes the window opens at, inside the frame, and written as pictures
//! when DEMO_SHOTS names a directory.

extern crate alloc;

mod agents_more;
mod agora_apart;
mod agora_shots;
mod agora_sizes;
mod approvals_named;
mod city;
mod contrast;
mod contrast_dots;
mod fault_sizes;
mod faults;
mod feet_tap;
mod framebuffer;
mod give_way;
mod half_open;
mod keys;
mod layout;
mod opens_on;
#[path = "../../../demo_screen_proofs/tests/screens/png.rs"]
mod png;
mod proof_shots;
mod receipt_shots;
mod recording_end;
mod recordings_sizes;
mod scaled;
mod shots;
mod street;
mod text_sizes;
mod tile_sizes;
mod timeline;
#[path = "../../../theme_proofs/src/wcag.rs"]
mod wcag;
mod work;
mod work_lines;
mod work_pages;

/// Screen pixels to a street pixel at 720 rows, as the capsule scales.
pub const K: usize = 3;

/// The street at `now` around `owner`, drawn and scaled to 1280x720 as the
/// capsule draws it.
pub fn scene_shot(
    city: &nonos_city::City,
    now: u64,
    owner: &city_scene::Owner,
) -> (Vec<u32>, city_scene::Scene) {
    let mut scene = city_scene::Scene::new();
    let (w, h) = (1280usize, 720usize);
    scene.below = city_scene::scene::BELOW + city::hud::foot() as i64 / K as i64;
    scene.render(city, now, owner, w / K, h / K);
    let mut px = vec![0xFF00_0000u32; w * h];
    let at = ((w - w / K * K) / 2, (h - h / K * K) / 2);
    scene.canvas.present(&mut px, w, (w, h), at, K);
    (px, scene)
}

/// Where the marker of each agent shows on that screen.
pub fn marks_on_screen(scene: &city_scene::Scene) -> Vec<(i32, i32, usize)> {
    let k = K as i64;
    scene.marks().into_iter().map(|(x, y, i)| ((x * k) as i32, (y * k) as i32, i)).collect()
}
