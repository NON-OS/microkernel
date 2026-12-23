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

//! Nothing a screen draws leaves its place, on every canvas the installer
//! can be handed, on the plain ground, where any pixel that is not the
//! ground was drawn.

use std::ops::Range;

use install_screen_proofs::displays::canvases;
use install_screen_proofs::install::ui::window::{WIN_H, WIN_W};
use nonos_brand::screen::layout::{layout, window_layout, Layout};
use nonos_brand::screen::theme::BACKDROP;
use nonos_toolkit::decorations::content_rect;

use crate::cases::{cases, full_frame, window_frame};
use crate::shot::Shot;

fn blank(shot: &Shot, xs: Range<u32>, ys: Range<u32>) -> bool {
    ys.into_iter().all(|y| {
        let row = (y * shot.w) as usize;
        shot.px[row + xs.start as usize..row + xs.end as usize].iter().all(|&p| p == BACKDROP)
    })
}

/// What holds full screen and in a window alike.
pub fn in_place(at: &str, shot: &Shot, l: &Layout) {
    let (w, h) = (shot.w, shot.h);
    assert!(blank(shot, 0..w, l.body_end..l.keys_y), "{at}: runs into the keys");
    assert!(!blank(shot, 0..w, l.keys_y..h), "{at}: no keys");
    assert!(blank(shot, 0..w, h - 8..h), "{at}: the keys run off the screen");
    let right = l.col_x + l.col_w + l.reach;
    assert!(blank(shot, right..w, 0..l.keys_y), "{at}: past the column");
    // The keys end short of the right margin, whatever else gives way.
    assert!(blank(shot, w - l.edge + l.px(8)..w, l.keys_y..h), "{at}: the keys are cut off");
}

#[test]
fn every_screen_stays_in_its_column_and_above_the_keys() {
    for (w, h) in canvases().into_iter().map(|c| (c.width, c.height)) {
        let l = layout(w, h);
        for case in cases() {
            let shot = full_frame(&(case.make)(), w, h, None);
            let at = format!("{w}x{h}, {}", case.name);
            in_place(&at, &shot, &l);
            assert!(blank(&shot, 0..l.edge - l.px(4), 0..h), "{at}: in the left margin");
            let rail = l.col_x - l.reach;
            assert!(blank(&shot, rail - l.px(8)..rail, 0..l.keys_y), "{at}: rail meets column");
        }
    }
}

#[test]
fn every_screen_fits_the_window() {
    let c = content_rect(WIN_W, WIN_H, false);
    let l = window_layout(c.w, c.h);
    for case in cases() {
        let shot = window_frame(&(case.make)(), c.w, c.h);
        in_place(&format!("the window, {}", case.name), &shot, &l);
    }
}
