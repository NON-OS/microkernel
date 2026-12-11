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
//! The parts of the street engine: the integer sine, the projection of the camera,
//! the near-plane cut, and the rasterizer facing and depth.

use nonos_city::street::camera::{Camera, NEAR};
use nonos_city::street::clip::{clip_near, Corner};
use nonos_city::street::draw::quad;
use nonos_city::street::surface::Flat;
use nonos_city::street::target::Target;
use nonos_city::street::trig::{cos, sin, v3, ONE, TURN};
use nonos_city::Frame;

#[test]
fn the_sine_table_turns_true() {
    assert_eq!((sin(0), cos(0)), (0, ONE));
    assert_eq!((sin(TURN / 4), cos(TURN / 4)), (ONE, 0));
    assert_eq!((sin(TURN / 2), cos(TURN / 2)), (0, -ONE));
    assert_eq!(sin(-TURN / 4), -ONE);
    for a in (0..TURN).step_by(37) {
        let r = sin(a) * sin(a) + cos(a) * cos(a);
        assert!((r - ONE * ONE).abs() < ONE * 8, "unit length at {a}");
    }
}

#[test]
fn the_camera_puts_ahead_in_the_middle_right_to_the_right_and_up_up() {
    let cam = Camera::new(v3(0, 0, 0), 0, 0, 1280, 720);
    let (x, y, _) = cam.project(cam.view(v3(0, 0, 5000)));
    assert_eq!((x >> 4, y >> 4), (cam.cx, cam.cy));
    let (x, _, _) = cam.project(cam.view(v3(-1000, 0, 5000)));
    assert!(x >> 4 > cam.cx, "south-facing, west is on the right");
    let (_, y, _) = cam.project(cam.view(v3(0, 1000, 5000)));
    assert!(y >> 4 < cam.cy);
    let east = Camera::new(v3(0, 0, 0), TURN / 4, 0, 1280, 720);
    assert!(east.view(v3(5000, 0, 0)).z > 4900, "a quarter turn faces east");
}

fn corner(z: i64) -> Corner {
    Corner { p: v3(z, 10, z), u: z, v: 0 }
}

#[test]
fn the_near_cut_keeps_what_is_in_front_and_only_that() {
    let front = [corner(500), corner(600), corner(700)];
    assert_eq!(clip_near(&front).len(), 3);
    assert!(clip_near(&[corner(-500), corner(-600), corner(-700)]).is_empty());
    let cut = clip_near(&[corner(-500), corner(600), corner(700)]);
    assert_eq!(cut.len(), 4);
    assert!(cut.iter().all(|c| c.p.z >= NEAR));
}

fn wall(t: &mut Target, cam: &Camera, z: i64, c: u32, flip: bool) {
    let mut k = [v3(-500, 0, z), v3(500, 0, z), v3(500, 1000, z), v3(-500, 1000, z)];
    if flip {
        k.reverse();
    }
    quad(t, cam, k, [(0, 0); 4], &Flat(c));
}

#[test]
fn a_face_is_drawn_from_the_front_only_and_the_nearer_one_wins() {
    let (w, h) = (64u32, 48u32);
    let mut px = vec![0u32; (w * h) as usize];
    let mut depth = vec![0u32; px.len()];
    let mut f = Frame::new(&mut px, w as usize, w, h).expect("a frame");
    let cam = Camera::new(v3(0, 500, -3000), 0, 0, w as i32, h as i32);
    let mut t = Target::new(&mut f, &mut depth, 0xFF00_0000);
    wall(&mut t, &cam, 0, 0xFF00_FF00, true);
    let back_only = t.frame.get(32, 21).expect("inside");
    wall(&mut t, &cam, 2000, 0xFFFF_0000, false);
    wall(&mut t, &cam, 0, 0xFF00_00FF, false);
    wall(&mut t, &cam, 1000, 0xFF00_FF00, false);
    let seen = t.frame.get(32, 21).expect("inside");
    assert_eq!(back_only, 0, "a face seen from behind is not drawn");
    assert_eq!(seen & 0xFF, 0xFF, "the nearest wall shows: {seen:08x}");
    assert_eq!(seen & 0x00FF_FF00, 0);
}
