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
//! The image viewer's text follows the chosen text size at every display
//! scale: a row steps by at least a drawn line, the gallery's header and a
//! tile's label hold their line, a panel holds each of its lines, and the
//! largest size draws about twice the rows the baseline does. Its own
//! binary, so setting the scales races no other test.

use apps_proofs::viewer::gallery;
use apps_proofs::viewer::gallery::layout::{cell_rect, grid, header_h, thumb_h, HEADER_Y};
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::font::ttf::{line_height, text_scale};

/// Mounted beside `gallery`, the module its `super::gallery` names.
#[path = "../../capsule_image_viewer/src/viewer/text.rs"]
mod text;

fn drawn() -> u32 {
    line_height(text::px()).max(0) as u32
}

fn every_row_holds_its_line(q: u32, steps: u8) {
    let at = format!("q={q} steps={steps}");
    let d = drawn();
    assert!(d > 0 && d <= text::line(), "{at}: a line {d} in a row {}", text::line());
    assert!(header_h() >= scale().px(HEADER_Y) + d, "{at}: the header holds the title");
    let cell = cell_rect(0, 0, &grid(scale().px(720)));
    assert!(cell.3 - thumb_h() >= d, "{at}: a tile's label row holds its line");
    for n in [1, 3, 9] {
        assert!(text::line_y(0, n - 1) + d <= text::panel_h(n), "{at}: {n} lines in their panel");
    }
    let words = "Gallery: 12 of 340, jpg";
    let w = text::width(words);
    assert!(text::panel_w(w) >= w + 2 * scale().px(text::INSET_X), "{at}: wide enough");
    let (bw, bh) = (w + 8, 3 * text::line());
    let mut px = vec![0u32; (bw * bh) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: bw, width: bw, height: bh };
    text::draw(&mut fb, 0, 0, words, 0xFFFF_FFFF);
    let inked = |y: u32| (0..bw).any(|x| px[(y * bw + x) as usize] != 0);
    let rows: Vec<u32> = (0..bh).filter(|&y| inked(y)).collect();
    assert!(!rows.is_empty(), "{at}: the words draw");
    assert!(*rows.last().unwrap() < text::line(), "{at}: and stay in their row");
    let right = (0..bw).rev().find(|&x| (0..bh).any(|y| px[(y * bw + x) as usize] != 0));
    assert!(right.unwrap_or(0) <= w + 1, "{at}: no wider than measured");
}

#[test]
fn the_viewer_text_follows_the_text_size_at_every_scale() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            every_row_holds_its_line(q, steps);
        }
        text_scale::set_steps(1);
        let base = text::line();
        text_scale::set_steps(text_scale::step_count() - 1);
        assert!(text::line() * 10 >= base * 18, "q={q}: the largest size grows the rows");
    }
    text_scale::set_steps(1);
    set_scale(4);
}
