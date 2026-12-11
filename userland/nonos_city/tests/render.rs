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
//! The parts of the renderer: colour mixing, the camera fit, and the shapes
//! everything is built of.

use nonos_city::render::facade::Blank;
use nonos_city::render::frame::{mix, shade};
use nonos_city::render::iso::{Camera, ZOOMS};
use nonos_city::render::prism::{diamond, prism, Prism};
use nonos_city::Frame;

fn canvas(w: u32, h: u32) -> Vec<u32> {
    vec![0xFF00_0000; (w * h) as usize]
}

#[test]
fn mixing_runs_from_one_colour_to_the_other() {
    assert_eq!(mix(0xFF10_2030, 0xFFF0_E0D0, 0), 0xFF10_2030);
    assert_eq!(mix(0xFF10_2030, 0xFFF0_E0D0, 256), 0xFFF0_E0D0);
    assert_eq!(shade(0xFF80_8080, 128), 0xFF40_4040);
}

#[test]
fn the_camera_fits_the_city_and_zooms_out_as_it_grows() {
    let small = Camera::fit(5, 1280, 720);
    let large = Camera::fit(200, 1280, 720);
    assert_eq!(small.hw, ZOOMS[0]);
    assert!(large.hw < small.hw);
    let (x, _) = large.centre(0, 0);
    assert!((0..1280).contains(&x), "the centre block is on screen");
}

#[test]
fn a_diamond_is_symmetric_about_its_middle() {
    let (w, h) = (64, 40);
    let mut px = canvas(w, h);
    let mut f = Frame::new(&mut px, w as usize, w, h).unwrap();
    diamond(&mut f, 32, 20, 16, 0xFFFF_FFFF);
    let lit = |x: u32, y: u32| px[(y * w + x) as usize] == 0xFFFF_FFFF;
    for y in 0..h {
        for x in 0..w {
            assert_eq!(lit(x, y), lit(63 - x, y), "left and right at ({x}, {y})");
            assert_eq!(lit(x, y), lit(x, 39 - y), "top and bottom at ({x}, {y})");
        }
    }
    assert!(lit(16, 19) && lit(47, 20) && !lit(15, 20) && !lit(32, 11));
}

#[test]
fn a_prism_shows_its_roof_above_its_two_walls() {
    let (w, h) = (64, 64);
    let mut px = canvas(w, h);
    let mut f = Frame::new(&mut px, w as usize, w, h).unwrap();
    let p = Prism {
        cx: 32,
        cy: 48,
        a: 12,
        h: 20,
        top: 0xFF00_00FF,
        left: 0xFF00_FF00,
        right: 0xFFFF_0000,
    };
    prism(&mut f, &p, &Blank);
    let at = |x: u32, y: u32| px[(y * w + x) as usize];
    assert_eq!(at(32, 28), 0xFF00_00FF, "roof");
    assert_eq!(at(26, 40), 0xFF00_FF00, "left wall");
    assert_eq!(at(38, 40), 0xFFFF_0000, "right wall");
    assert_eq!(at(32, 60), 0xFF00_0000, "nothing below the footprint");
}
