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
//! The art directions' grade (capsule_city city/grade.rs, tokens in
//! nonos_toolkit design::city_theme): one hue at the brightness of each pixel
//! with refusals and warnings kept, a phosphor trail that fades, a scanline.

#[path = "../../../capsule_city/src/city/grade.rs"]
mod grade_rs;

use grade_rs::{persist, scale, tone, Grade};
use nonos_toolkit::design::city_theme::{CITY_THEMES, GLACIER, NEON_NOIR, PHOSPHOR};

const RED: u32 = 0x00FF_3048;
const AMBER: u32 = 0x00FF_B02E;
const CYAN: u32 = 0x002C_F2FF;

#[test]
fn a_mono_theme_keeps_brightness_order_and_the_alarm_hues() {
    let ink = PHOSPHOR.mono.expect("phosphor is one hue");
    assert_eq!(tone(RED, ink, true, PHOSPHOR.lift), RED, "a refusal keeps its red");
    assert_eq!(tone(AMBER, ink, true, PHOSPHOR.lift), AMBER, "a warning keeps its amber");
    let (dim, bright) = (tone(0x0020_2020, ink, true, 256), tone(CYAN, ink, true, 256));
    assert!((bright >> 8) & 0xFF > (dim >> 8) & 0xFF, "brighter stays brighter");
    assert_eq!(tone(0, ink, true, PHOSPHOR.lift), 0, "black stays black");
    assert_ne!(tone(RED, ink, false, 256), RED);
    // The lift raises the ink of a dark record, and never past full brightness.
    let (plain, lifted) =
        (tone(0x0010_1418, ink, true, 256), tone(0x0010_1418, ink, true, PHOSPHOR.lift));
    assert!((lifted >> 8) & 0xFF > (plain >> 8) & 0xFF);
    assert_eq!(tone(0x00FF_FFFF, ink, false, PHOSPHOR.lift), ink & 0x00FF_FFFF);
}

#[test]
fn a_trail_fades_over_frames_and_a_scanline_darkens_alternate_rows() {
    let mut held = 0x00FF_FFFF;
    for _ in 0..40 {
        held = persist(0, held, PHOSPHOR.persist);
    }
    assert!(held & 0xFF < 8, "after 40 frames the trail has gone: {held:06x}");
    assert_eq!(scale(0x0080_8080, 128), 0x0040_4040);
    let mut g = Grade::default();
    let mut px = vec![0x00FF_FFFFu32; 4 * 2];
    g.apply(&PHOSPHOR, (&mut px, 4), (4, 2), true);
    assert!(px[4] & 0xFF00 < px[0] & 0xFF00, "the odd row is darker");
}

#[test]
fn neon_noir_draws_the_city_s_own_colours_and_the_themes_are_distinct() {
    let mut g = Grade::default();
    let mut px = vec![CYAN; 2];
    g.apply(&NEON_NOIR, (&mut px, 2), (2, 1), true);
    assert_eq!(px[0] & 0x00FF_FFFF, CYAN);
    let keys: Vec<_> = CITY_THEMES.iter().map(|t| t.key).collect();
    assert_eq!(keys, ["glacier", "neon-noir", "phosphor"], "the City opens in glacier");
    assert_ne!(PHOSPHOR.mono, GLACIER.mono);
}

#[test]
fn a_run_of_one_colour_grades_as_each_pixel_alone_would() {
    let row = [CYAN, CYAN, RED, RED, 0x0020_2020, CYAN, CYAN, AMBER];
    for theme in CITY_THEMES.iter() {
        let mut px = row.to_vec();
        Grade::default().apply(theme, (&mut px, 8), (8, 1), false);
        let alone: Vec<u32> = row.iter().map(|&p| theme.ink(p)).collect();
        assert_eq!(px, alone, "{}: a run graded differently from its pixels", theme.key);
    }
}

#[test]
fn a_still_city_leaves_no_trail() {
    let mut g = Grade::default();
    let mut lit = vec![0x00FF_FFFFu32; 4];
    g.apply(&PHOSPHOR, (&mut lit, 4), (4, 1), true);
    let mut dark = vec![0u32; 4];
    g.apply(&PHOSPHOR, (&mut dark, 4), (4, 1), true);
    assert_ne!(dark[0] & 0xFF00, 0, "a moving city keeps a trail");
    let mut dark = vec![0u32; 4];
    g.apply(&PHOSPHOR, (&mut dark, 4), (4, 1), false);
    assert_eq!(dark, vec![0; 4], "a still city kept a trail");
}
