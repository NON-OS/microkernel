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

//! A toast at every text size up to the largest, on the screens a person
//! meets: its text, of as many bytes as a toast keeps, is drawn whole in
//! its box, every word and every letter, never cut with `…`, and no toast
//! is taller than the tallest the stack makes room for. A two-line toast,
//! as toasts were, cuts the same text at the largest size. Its own binary,
//! so setting the scale and the text size races no other test.

use desktop_proofs::shell_toast_view::{tallest, toast, TEXT_MOST};
use desktop_proofs::ui_font::set_scale;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::widgets::{Rect, Toast};

/// Each screen's display scale in quarters (state/scale.rs).
const QUARTERS: [u32; 4] = [4, 5, 6, 8];

/// Texts of up to `TEXT_MOST` bytes: words of the widest letter, one word
/// with no space, and lines the shell says, cut to what a toast keeps.
const TEXTS: [&str; 5] = [
    "W W W W W W W W W W W W W W W W W W W W W W W W ",
    "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW",
    "The capsule store could not be read, so no Linux programs this boot",
    "Wi-Fi: the network has no internet",
    "A program refused a window for its share of the scene",
];

/// `text` cut to the bytes a toast keeps, at a char boundary.
fn kept(text: &str) -> &str {
    let mut end = text.len().min(TEXT_MOST);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn letters(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

#[test]
fn every_toast_reads_whole_at_every_text_size() {
    for q in QUARTERS {
        set_scale(q);
        for steps in 0..8 {
            text_scale::set_steps(steps);
            let say = format!("scale {q}/4 size {steps}");
            let tallest = tallest();
            for text in TEXTS.map(kept) {
                let t = toast(text);
                let (w, h) = t.size();
                assert!(h <= tallest, "{say}: {text} taller than the stack's room");
                let shown = t.shown(Rect { x: 0, y: 0, w, h });
                assert!(shown.iter().all(|l| !l.contains('…')), "{say}: {shown:?}");
                assert_eq!(letters(&shown.concat()), letters(text), "{say}: {shown:?}");
            }
        }
    }
    // As toasts were, at most two lines: the largest size cut the text.
    set_scale(4);
    text_scale::set_steps(7);
    let two = Toast::new(TEXTS[1]);
    let (w, h) = two.size();
    assert!(two.shown(Rect { x: 0, y: 0, w, h }).concat().contains('…'));
    text_scale::set_steps(1);
}
