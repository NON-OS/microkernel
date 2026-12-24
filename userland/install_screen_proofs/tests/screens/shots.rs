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

//! The goldens, and the frames written out to be looked at: SETUP_SHOTS=dir
//! writes each there as a PNG on the picture, at SETUP_SIZE (1920x1080
//! unless given), and the window of each beside it.

use std::path::Path;

use install_screen_proofs::install::ui::window::{WIN_H, WIN_W};
use nonos_brand::pictures::behind;
use nonos_brand::screen::art::{bake, WORK};
use nonos_toolkit::decorations::content_rect;
use nonos_wallpapers::PINS;

use crate::cases::{cases, full_frame, window_frame};
use crate::golden::check;
use crate::png::encode;
use crate::shot::Shot;

const WALLPAPERS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-data/wallpapers/");

/// The picture behind the screens on a canvas of `w` by `h`.
pub fn picture(w: u32, h: u32) -> Vec<u32> {
    let slug = PINS[behind().expect("it is pinned")].slug;
    let slug = std::str::from_utf8(slug).expect("a slug");
    let jpeg = std::fs::read(format!("{WALLPAPERS}{slug}.jpg")).expect("a wallpaper");
    let mut out = vec![0; (w * h) as usize];
    assert!(bake(&jpeg, &mut out, w as usize, (w, h), &mut vec![0; WORK]), "it decodes");
    out
}

#[test]
fn every_screen_keeps_its_golden() {
    for case in cases() {
        let shot = full_frame(&(case.make)(), 1920, 1080, None);
        check(&format!("install_{}", case.name), &shot);
    }
}

/// The densest screens at the other two sizes, and in the window.
#[test]
fn the_fullest_screens_keep_their_goldens_at_every_size() {
    for name in ["02_proofs", "04_erase_typed", "05_update_erase", "10_installed"] {
        let case = cases().find(|c| c.name == name).expect(name);
        let s = (case.make)();
        for (w, h) in [(1280, 720), (3840, 2160)] {
            check(&format!("install_{name}"), &full_frame(&s, w, h, None));
        }
        let c = content_rect(WIN_W, WIN_H, false);
        check(&format!("install_{name}_window"), &window_frame(&s, c.w, c.h));
    }
}

/// One screen held at every size, picture and all.
#[test]
fn a_screen_on_its_picture_keeps_its_goldens() {
    let case = cases().find(|c| c.name == "04_erase").expect("it is one");
    let s = (case.make)();
    for (w, h) in [(1280, 720), (1920, 1080), (3840, 2160)] {
        let shot = full_frame(&s, w, h, Some(&picture(w, h)));
        check(&format!("install_04_erase_picture_{w}x{h}_halved"), &crate::halve::halved(&shot));
    }
}

#[test]
fn frames_are_written_when_asked() {
    let Ok(dir) = std::env::var("SETUP_SHOTS") else { return };
    let size = std::env::var("SETUP_SIZE").unwrap_or("1920x1080".into());
    let (w, h) = size.split_once('x').expect("WxH");
    let (w, h) = (w.parse().expect("a width"), h.parse().expect("a height"));
    let art = picture(w, h);
    let c = content_rect(WIN_W, WIN_H, false);
    for case in cases() {
        let s = (case.make)();
        let write = |name: String, shot: Shot| {
            std::fs::write(Path::new(&dir).join(name), encode(&shot)).expect("written");
        };
        write(format!("{}.png", case.name), full_frame(&s, w, h, Some(&art)));
        write(format!("window_{}.png", case.name), window_frame(&s, c.w, c.h));
    }
}
