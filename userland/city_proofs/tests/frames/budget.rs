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

//! The City within its heap: with no room for its caches the neon city keeps
//! no tower sprite and no sea and draws the same picture; the looks let go
//! what only the look not shown keeps, but for the buffers of the neon city; the
//! grade keeps no trail it has no room for, the frame then graded as with
//! motion off.

use city_neon::iso::TILE;
use city_neon::Neon;
use nonos_toolkit::design::city_theme::CITY_THEMES;

use super::neon::neon_city;
use crate::city::grade::Grade;
use crate::city::looks::{Look, Looks};

#[test]
fn with_no_room_the_neon_city_keeps_nothing_and_draws_the_same() {
    let city = neon_city();
    let (mut roomy, mut tight) = (Neon::default(), Neon::default());
    tight.kept.room = Some(0);
    for f in 0..12u64 {
        let at = (city.t_ms, f * 16);
        roomy.render_with(&city, at, (TILE * 4, TILE * 4), 1, 320, 180);
        tight.render_with(&city, at, (TILE * 4, TILE * 4), 1, 320, 180);
        assert!(roomy.out == tight.out, "frame {f}: the picture differs without caches");
    }
    assert!(roomy.kept.bytes() > 0, "with room the sprites are kept");
    assert_eq!(tight.kept.bytes(), 0, "a sprite was kept with no room");
}

#[test]
fn the_looks_let_go_what_the_look_not_shown_keeps() {
    let city = neon_city();
    let (w, h) = (640u32, 360u32);
    let mut px = vec![0u32; (w * h) as usize];
    let mut looks = Looks::default();
    let at = (city.t_ms, 0);
    looks.draw(Look::Model, &city, at, (&mut px, w as usize), (w, h)).unwrap();
    assert!(looks.model.layer_bytes() > 0);
    // The first neon frame takes its buffers and keeps no tower; the next
    // keeps them in the room left with the buffers held (looks.rs).
    looks.draw(Look::Neon, &city, at, (&mut px, w as usize), (w, h)).unwrap();
    looks.draw(Look::Neon, &city, at, (&mut px, w as usize), (w, h)).unwrap();
    assert_eq!(looks.model.layer_bytes(), 0, "the model's layer kept under the neon look");
    assert!(looks.neon.g.w > 1 && looks.neon.kept.bytes() > 0);
    looks.draw(Look::Blueprint, &city, at, (&mut px, w as usize), (w, h)).unwrap();
    assert_eq!(looks.neon.kept.bytes(), 0, "the kept towers held under the blueprint");
    assert!(looks.neon.g.w > 1, "the neon city's buffers kept, for its return");
}

#[test]
fn a_grade_with_no_room_keeps_no_trail() {
    let (w, h) = (64u32, 32u32);
    let lit = vec![0x00FF_FFFFu32; (w * h) as usize];
    let theme = &CITY_THEMES[2];
    let (mut tight, mut still) = (Grade::default(), Grade::default());
    tight.room = Some(0);
    for frame in [lit.clone(), vec![0; (w * h) as usize]] {
        let (mut a, mut b) = (frame.clone(), frame);
        tight.apply(theme, (&mut a, w as usize), (w, h), true);
        still.apply(theme, (&mut b, w as usize), (w, h), false);
        assert_eq!(a, b, "a trail was drawn with no room for it");
    }
}

#[test]
fn a_trail_is_taken_with_room_to_spare_and_let_go_short_of_it() {
    let (w, h) = (64u32, 32u32);
    let need = (w * h * 4) as usize;
    let spare = 8 << 20;
    let theme = &CITY_THEMES[2];
    let lit = vec![0x00FF_FFFFu32; (w * h) as usize];
    let dark = vec![0u32; (w * h) as usize];
    // Whether a lit frame then a dark one leaves a trail at `rooms`.
    let trails = |rooms: [Option<usize>; 2]| {
        let mut g = Grade::default();
        let mut out = Vec::new();
        for (frame, room) in [lit.clone(), dark.clone()].into_iter().zip(rooms) {
            g.room = room;
            let mut px = frame;
            g.apply(theme, (&mut px, w as usize), (w, h), true);
            out = px;
        }
        out.iter().any(|&p| p & 0x00FF_FFFF != 0)
    };
    assert!(!trails([Some(need + spare - 1); 2]), "taken without its spare");
    assert!(trails([Some(need + spare); 2]), "not taken with its spare");
    assert!(trails([Some(need + spare), Some(spare)]), "let go with its spare left");
    assert!(!trails([Some(need + spare), Some(spare - 1)]), "kept short of its spare");
}
