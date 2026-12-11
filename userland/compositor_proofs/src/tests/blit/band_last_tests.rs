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
//! The band is the last thing a frame draws, read from the compositor
//! own source, so nothing a client draws or places can cover it; and its
//! glyphs face the right way, read from the art, not through `set`.

const COMPOSITE: &str = include_str!("../../../../compositor/src/frame_pacer/composite.rs");

#[test]
fn the_band_is_drawn_last() {
    let after = &COMPOSITE[COMPOSITE.find("super::indicator_band::draw(").expect("drawn")..];
    let rest = after[after.find(";\n").expect("one statement") + 2..].trim_start();
    assert!(rest.starts_with('}'), "nothing is drawn after the band: {}", &rest[..20]);
}

#[test]
fn the_glyphs_face_the_right_way() {
    use crate::frame_pacer::band_glyphs::{CAMERA, LOCK, MICROPHONE, SCREEN};
    assert_eq!((CAMERA[2], CAMERA[4]), (0b11_1111_0001, 0b11_1111_0111), "the lens on the right");
    assert_eq!((MICROPHONE[0], MICROPHONE[8]), (0b00_0111_1000, 0b00_0011_0000));
    assert_eq!((SCREEN[0], SCREEN[1], SCREEN[7]), (0b11_1111_1111, 0b10_0000_0001, 0b00_0011_0000));
    assert_eq!((LOCK[1], LOCK[6]), (0b00_1000_0100, 0b11_1100_1111), "the keyhole in the body");
    let set = crate::frame_pacer::band_glyphs::set;
    assert!(set(&CAMERA, 9, 2) && !set(&CAMERA, 6, 2) && !set(&CAMERA, 0, 0));
    assert!(set(&LOCK, 2, 1) && !set(&LOCK, 4, 6) && !set(&LOCK, 10, 0) && !set(&LOCK, 0, 10));
}

const SPLASH: &str = include_str!("../../../../capsule_boot_splash/src/warning.rs");

fn token(src: &str, name: &str) -> u32 {
    let line = src.lines().find(|l| l.starts_with(&format!("pub const {name}: u32"))).expect(name);
    let hex = line.split("0x").nth(1).expect("a hex value").trim_end_matches(';').replace('_', "");
    u32::from_str_radix(&hex, 16).expect("hex")
}

fn luminance(c: u32) -> f64 {
    let lin = |v: u32| {
        let s = f64::from(v) / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin((c >> 16) & 0xFF) + 0.7152 * lin((c >> 8) & 0xFF) + 0.0722 * lin(c & 0xFF)
}

fn contrast(a: u32, b: u32) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// The band keeps its own fixed colours, as no client can restyle what it
/// is drawn in: an opaque ground, each mark lit in a colour of its own that
/// reads on it at 3:1 or more, off dim but still there, and the DMA line the
/// splash red. The bar of the shell now takes the theme roles
/// (capsule_desktop_shell render/palette/from_roles.rs), so the band no
/// longer reads its colours from the tokens of the shell.
#[test]
fn the_band_is_opaque_and_its_marks_read_on_it() {
    use crate::frame_pacer::indicator_band::*;
    assert_eq!(BAND_ARGB >> 24, 0xFF, "nothing shows through the band");
    let lit = [CAMERA_ON, MICROPHONE_ON, SCREEN_ON, TRUSTED_ON];
    for (i, &on) in lit.iter().enumerate() {
        assert_eq!(on >> 24, 0xFF, "mark {i} is opaque");
        assert!(contrast(on, BAND_ARGB) >= 3.0, "mark {i} reads on the band");
        assert!(contrast(on, BAND_ARGB) > contrast(MARK_OFF, BAND_ARGB), "mark {i} outshines off");
        assert!(lit[i + 1..].iter().all(|&o| o != on), "mark {i} has a colour of its own");
    }
    assert_ne!(MARK_OFF, BAND_ARGB, "off is dim, not gone");
    assert_eq!(MARK_OFF >> 24, 0xFF, "off is dim, not gone");
    assert!(contrast(DMA_UNCONFINED, BAND_ARGB) >= 3.0, "the DMA line reads on the band");
    assert_eq!(token(SPLASH, "RED"), DMA_UNCONFINED, "the splash's line is the band's red");
}
