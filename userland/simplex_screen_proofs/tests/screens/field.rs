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

//! A one-line field drawn on its own: the caret of an empty field stands
//! clear of the hint beside it.

use nonos_app_skeleton::PaintBuffer;
use simplex_screen_proofs::ui::metrics::Metrics;
use simplex_screen_proofs::ui::paint_field::{field, Field};
use simplex_screen_proofs::ui::theme::colors;

const W: u32 = 300;
const H: u32 = 34;

/// The columns of the field's inside holding the hint's ink, and those
/// holding the caret's.
fn ink(focused: bool) -> (Vec<u32>, Vec<u32>) {
    let (m, c) = (Metrics::now(), colors());
    let mut px = vec![0u32; (W * H) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: W, width: W, height: H };
    field(&mut fb, &Field { x: 0, y: 0, w: W, h: H, focused }, "", "name", m, &c);
    let (mut hint, mut caret) = (Vec::new(), Vec::new());
    for x in 4..W - 4 {
        let col: Vec<u32> = (12..H - 12).map(|y| px[(y * W + x) as usize] & 0xFF_FFFF).collect();
        if col.contains(&(c.accent & 0xFF_FFFF)) {
            caret.push(x);
        } else if col.iter().any(|&p| p != c.ground & 0xFF_FFFF) {
            hint.push(x);
        }
    }
    (hint, caret)
}

#[test]
fn the_caret_of_an_empty_field_stands_clear_of_its_hint() {
    let (hint, caret) = ink(true);
    let (Some(&first), Some(&right)) = (hint.first(), caret.last()) else {
        panic!("a hint and a caret: {hint:?} {caret:?}")
    };
    assert!(first > right + 1, "the hint starts at {first}, the caret ends at {right}");
    let (still, none) = ink(false);
    assert!(none.is_empty() && !still.is_empty(), "no caret without the keys");
}
