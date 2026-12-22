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

//! The lock screen on a screen too small for its bar (render/locked.rs): the
//! bar is drawn only where the screen has every row of it, so a short or a
//! narrow screen is filled with the ground and nothing is written past it;
//! one exactly tall enough has its bar.

use nonos_toolkit::theme::{from_theme, theme_of};

use crate::locked::draw_locked;
use crate::state::Context;

/// Words after the screen, which no draw may touch.
const TAIL: usize = 64 * 48;
const UNTOUCHED: u32 = 0xDEAD_BEEF;

/// The screen drawn locked: its pixels, and whether the tail after it held.
fn drawn(w: u32, h: u32) -> (Vec<u32>, bool) {
    let n = (w * h) as usize;
    let mut px = vec![UNTOUCHED; n + TAIL];
    let ctx = Context::new(1, 2, 3, w, h, w * 4, px.as_mut_ptr() as u64);
    draw_locked(&ctx, &from_theme(&theme_of(0, false)));
    let held = px[n..].iter().all(|&c| c == UNTOUCHED);
    px.truncate(n);
    (px, held)
}

#[test]
fn a_screen_too_short_or_too_narrow_for_the_bar_is_ground_alone() {
    let ground = from_theme(&theme_of(0, false)).bg.argb();
    for (w, h) in [(64, 36), (64, 40), (64, 47), (20, 200), (31, 64)] {
        let (px, held) = drawn(w, h);
        assert!(held, "{w}x{h}: nothing written past the screen");
        assert!(px.iter().all(|&c| c == ground), "{w}x{h}: no bar");
    }
}

#[test]
fn a_screen_just_tall_enough_has_its_bar() {
    let bar = from_theme(&theme_of(0, false)).accent.argb();
    let (w, h) = (64, 0x20 + 16);
    let (px, held) = drawn(w, h);
    assert!(held);
    assert_eq!(px[(0x20 * w + 20) as usize], bar);
}
