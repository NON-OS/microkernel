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
//! Drawing: the frame lands of an image where it is put and faces either way,
//! its first colours are the dress given, its panes lit or dark; light
//! adds; the picture is scaled up whole; the art decodes; windows light by
//! work and tests; a builder wears a hard hat.

use city_scene::art::Art;
use city_scene::canvas::{Canvas, Pen, PLAIN};
use city_scene::dress::dress;
use city_scene::present::add;
use city_scene::windows::{lit, Light};
use nonos_scene::npx::Image;

/// A 2 by 1 image, one frame: index 1 then index 2, with 2 twin 3.
fn image() -> Image {
    let mut b = b"NPX1".to_vec();
    b.extend([2, 0, 1, 0, 1, 3, 10, 0, 0, 20, 0, 0, 30, 0, 0, 1, 1, 3, 3, 1, 1, 1, 2]);
    Image::read(&b).expect("a well made image")
}

#[test]
fn a_frame_lands_dressed_turned_and_lit_or_dark() {
    let img = image();
    let mut c = Canvas::new(4, 2);
    c.draw(&img, (1, 1), PLAIN, |_, _| true);
    assert_eq!(&c.px[5..7], [0xFF0A_0000, 0xFF14_0000]);
    c.draw(&img, (1, 0), Pen { flip: true, ..PLAIN }, |_, _| false);
    assert_eq!(&c.px[1..3], [0xFF1E_0000, 0xFF0A_0000], "turned, and 2 unlit is its twin");
    let dress = [0xFF00_FF00];
    c.draw(&img, (2, 1), Pen { dress: &dress, ..PLAIN }, |_, _| true);
    assert_eq!(c.px[6], 0xFF00_FF00);
    c.draw(&img, (-1, -5), PLAIN, |_, _| true);
}

#[test]
fn light_adds_and_the_picture_scales_whole() {
    assert_eq!(add(0xFF10_2030, 0xFFFF_FFFF, 256), 0xFFFF_FFFF);
    assert_eq!(add(0xFF10_2030, 0xFF20_2020, 128), 0xFF20_3040);
    let mut c = Canvas::new(2, 1);
    c.px = vec![0xFF00_0001, 0xFF00_0002];
    let mut out = vec![0u32; 6 * 3];
    c.present(&mut out, 6, (6, 3), (1, 0), 2);
    assert_eq!(&out[0..6], [0, 1 | 0xFF00_0000, 0xFF00_0001, 0xFF00_0002, 0xFF00_0002, 0]);
    assert_eq!(out[6..12], out[0..6]);
    assert!(out[12..].iter().all(|&p| p == 0));
    c.glow((0, 0), 3, 0xFFFF_FFFF, 256);
    assert!(c.px[0] > 0xFF00_0001);
}

#[test]
fn all_the_art_decodes_with_its_frames() {
    let art = Art::load();
    assert!(art.broken.is_empty(), "{:?}", art.broken);
    assert_eq!((art.worker.run.frames, art.worker.idle.frames), (8, 4));
    assert_eq!((art.builder.run.frames, art.owner.run.frames), (8, 8));
    assert!(art.towers.iter().all(|t| !t.dark.is_empty()), "every tower's panes can go dark");
}

#[test]
fn work_lights_every_pane_and_tests_their_share() {
    let busy = Light { share: None, busy: true };
    assert!(lit(busy, 3, (5, 9)));
    let idle = Light { share: None, busy: false };
    assert!(!lit(idle, 3, (5, 9)));
    let all = Light { share: Some(256), busy: false };
    let none = Light { share: Some(0), busy: false };
    assert!((0..200).all(|x| lit(all, 3, (x, x)) && !lit(none, 3, (x, x))));
}

#[test]
fn a_builder_wears_a_hard_hat_and_everyone_their_colour() {
    let (b, p) = (dress(0xFF40_80C0, 1, true), dress(0xFF40_80C0, 1, false));
    assert_eq!(b[0], 0xFF40_80C0);
    assert_eq!(b[..4], p[..4]);
    assert_ne!(b[4], p[4], "a hat, not hair");
    assert_eq!(dress(0xFF40_80C0, 6, true)[4], b[4], "every hard hat alike");
}
