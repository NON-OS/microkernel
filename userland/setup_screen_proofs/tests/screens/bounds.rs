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

//! Nothing a screen draws leaves its place: the fullest state of every step
//! on every canvas setup can be handed, on the plain ground, where any pixel
//! that is not the ground was drawn.

use setup_screen_proofs::displays::canvases;
use setup_screen_proofs::render::ink::{width, Style};
use setup_screen_proofs::render::layout::layout;
use setup_screen_proofs::render::theme::BACKDROP;
use setup_screen_proofs::server::order::APPEARANCE;

use crate::cases::CASES;
use crate::shot::Shot;
use crate::steps::frame;

fn blank(shot: &Shot, xs: std::ops::Range<u32>, ys: std::ops::Range<u32>) -> bool {
    ys.into_iter().all(|y| {
        let row = (y * shot.w) as usize;
        shot.px[row + xs.start as usize..row + xs.end as usize].iter().all(|&p| p == BACKDROP)
    })
}

#[test]
fn every_screen_stays_in_its_column_and_above_the_keys() {
    for c in canvases() {
        let (w, h) = (c.width, c.height);
        let l = layout(w, h);
        for case in &CASES {
            let shot = frame(case.step, w, h, case.set);
            let at = format!("{w}x{h}, {}", case.name);
            assert!(blank(&shot, 0..w, l.body_end..l.keys_y), "{at}: runs into the keys");
            assert!(blank(&shot, 0..w, h - l.px(20)..h), "{at}: the keys run off the screen");
            let right = match case.step {
                APPEARANCE => w - l.edge,
                _ => l.col_x + l.col_w + l.reach,
            };
            assert!(blank(&shot, right..w, 0..l.keys_y), "{at}: past the column");
            // The first stroke of a letter may lean a pixel or two over its edge.
            assert!(blank(&shot, 0..l.edge - l.px(4), 0..h), "{at}: in the left margin");
            let rail = l.col_x - l.reach;
            assert!(blank(&shot, rail - l.px(8)..rail, 0..l.keys_y), "{at}: rail and column meet");
            assert!(!blank(&shot, 0..w, l.keys_y..h), "{at}: no keys");
        }
    }
}

/// The release stands at the right of the keys; the space before it is free. A
/// canvas under 1280 wide may have room for the keys alone.
#[test]
fn the_keys_stop_short_of_the_release() {
    for c in canvases() {
        let (w, h) = (c.width, c.height);
        let l = layout(w, h);
        let from = w - l.edge - width(&l, &nonos_brand::release(), Style::Hint);
        for case in &CASES {
            let shot = frame(case.step, w, h, case.set);
            let gap = blank(&shot, from - l.px(24)..from, l.keys_y..h);
            let margin = blank(&shot, w - l.edge + l.px(4)..w, l.keys_y..h);
            assert!(gap || w < 1280 && margin, "{w}x{h}, {}", case.name);
        }
    }
}
