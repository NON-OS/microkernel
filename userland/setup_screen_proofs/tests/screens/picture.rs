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

//! The screens as they are shown, on the picture. SETUP_SHOTS=dir writes
//! each frame there as a PNG, at SETUP_SIZE (1920x1080 unless given).

use std::path::Path;

use nonos_brand::pictures::behind;
use nonos_brand::screen::picture::{half, SIZE};
use nonos_toolkit::image::jpeg::decode_jpeg_argb8888;
use nonos_wallpapers::PINS;
use setup_screen_proofs::render::art::{bake, ground, WORK};
use setup_screen_proofs::render::theme::{BACKDROP, FG};
use setup_screen_proofs::server::order::{APPEARANCE, ROUTE};

use crate::cases::CASES;
use crate::golden::check;
use crate::png::encode;
use crate::shot::Shot;
use crate::steps::frame;

const WALLPAPERS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-data/wallpapers/");

/// The file of wallpaper `index`, as the store carries it.
pub fn wallpaper(index: usize) -> Vec<u8> {
    let slug = std::str::from_utf8(PINS[index].slug).expect("a slug");
    std::fs::read(format!("{WALLPAPERS}{slug}.jpg")).expect("a wallpaper")
}

/// The picture made for a canvas of `w` by `h`.
pub fn picture(w: u32, h: u32) -> Vec<u32> {
    shaded(behind().expect("it is pinned"), w, h)
}

/// The one made from wallpaper `index`.
pub fn shaded(index: usize, w: u32, h: u32) -> Vec<u32> {
    let mut out = vec![0; (w * h) as usize];
    let jpeg = wallpaper(index);
    assert!(bake(&jpeg, &mut out, w as usize, (w, h), &mut vec![0; WORK]), "it decodes");
    out
}

/// Wallpaper `index` as the Appearance step shows it.
pub fn small(index: usize) -> Vec<u32> {
    let mut px = vec![0; WORK];
    let size = decode_jpeg_argb8888(&wallpaper(index), &mut px).expect("it decodes");
    assert_eq!((size.width, size.height), (2 * SIZE.0, 2 * SIZE.1), "wallpaper {index}");
    half(&px).expect("memory")
}

#[test]
fn frames_are_written_when_asked() {
    let Ok(dir) = std::env::var("SETUP_SHOTS") else { return };
    let size = std::env::var("SETUP_SIZE").unwrap_or("1920x1080".into());
    let (w, h) = size.split_once('x').expect("WxH");
    let (w, h) = (w.parse().expect("a width"), h.parse().expect("a height"));
    // SETUP_ART shows the screens on another wallpaper, by its slug.
    let art = std::env::var("SETUP_ART").ok().and_then(|slug| {
        PINS.iter().position(|p| p.slug == slug.as_bytes()).map(|i| shaded(i, w, h))
    });
    let art = art.unwrap_or_else(|| picture(w, h));
    for case in &CASES {
        let shot: Shot = frame(case.step, w, h, |ctx| {
            (case.set)(ctx);
            ctx.art = art.as_ptr() as u64;
            if case.step == APPEARANCE {
                ctx.previews.hold(ctx.wall_sel, Some(small(ctx.wall_sel.into())), ctx.wall_sel);
            }
        });
        let path = Path::new(&dir).join(format!("{}.png", case.name));
        std::fs::write(path, encode(&shot)).expect("written");
    }
}

/// One frame held at every size, picture and all; the others are held
/// on the plain ground, where they are a hundredth of the size.
#[test]
fn a_screen_on_its_picture_keeps_its_goldens() {
    for (w, h) in [(1280, 720), (1920, 1080), (3840, 2160)] {
        let art = picture(w, h);
        let shot = frame(ROUTE, w, h, |ctx| ctx.art = art.as_ptr() as u64);
        check(&format!("setup_08_route_picture_{w}x{h}_halved"), &crate::halve::halved(&shot));
    }
}

/// Without the picture every screen still draws, on one plain colour.
#[test]
fn no_picture_leaves_a_plain_ground() {
    let mut px = vec![1; 64];
    ground(&mut px, None, false);
    assert!(px.iter().all(|&p| p == BACKDROP));
    ground(&mut px, Some(&[7; 32]), false);
    assert!(px.iter().all(|&p| p == BACKDROP), "a picture of another size is not shown");
    for case in &CASES {
        let shot = frame(case.step, 1280, 720, case.set);
        let plain = shot.px.iter().filter(|&&p| p == BACKDROP).count();
        assert!(plain * 10 > shot.px.len() * 4, "{}: the ground is not plain", case.name);
        assert!(shot.px.contains(&FG), "{}: no text", case.name);
    }
}

#[test]
fn a_picture_that_does_not_decode_is_refused() {
    let mut out = vec![0; 64 * 36];
    let jpeg = wallpaper(0);
    assert!(!bake(&jpeg, &mut out, 64, (64, 36), &mut [0; 16]), "no room to decode it into");
    let work = &mut vec![0; WORK];
    assert!(!bake(&jpeg, &mut out, 32, (64, 36), work), "rows shorter than the canvas");
    assert!(!bake(&jpeg[..jpeg.len() / 2], &mut out, 64, (64, 36), work), "half a file");
}
