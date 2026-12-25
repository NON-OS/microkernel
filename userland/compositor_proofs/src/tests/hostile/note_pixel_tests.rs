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

//! The note as composed (frame_pacer/compose.rs, window_note.rs): drawn
//! over the window it is of and under any window over it, along the
//! window's bottom with the program's own pixels kept above it, a plain
//! panel under an undrawn window, the same pixels however the frame's
//! damage cuts it, and nothing at all changed for a window with no note.

use crate::damage::Rect;
use crate::frame_pacer::compose::BACKGROUND_ARGB;
use crate::frame_pacer::window_note::{strip, LINE_ARGB, PANEL_ARGB, STRIP_ARGB, TEXT_ARGB};
use crate::scene::watch::BLANK_MS;

use super::rig::Desk;

const W: u32 = 640;
const H: u32 = 400;
const APP: u32 = 0xFF33_6699;

/// A window that asked for far past the screen, its notes looked at.
fn huge_desk() -> (Desk, u64) {
    let mut d = Desk::new(W, H);
    let h = d.window(7, 1, (40, 30), (100_000, 300), APP);
    d.scene.set_opaque(7, h, true);
    d.look(1, |_| false);
    (d, h)
}

#[test]
fn a_huge_window_says_so_along_its_bottom_and_keeps_its_own_pixels_above() {
    let (mut d, h) = huge_desk();
    d.compose(d.all());
    let l = d.layer(h);
    let s = strip(&l, H).expect("noted").rect;
    assert!(s.height < l.height / 2, "the note leaves the window its room");
    for y in l.y..s.y {
        for x in (l.x..l.x + l.width).step_by(7) {
            assert_eq!(d.at(x, y), APP, "the program's pixel at {x},{y}");
        }
    }
    for x in s.x..s.x + s.width {
        assert_eq!(d.at(x, s.y), LINE_ARGB, "the warning line at {x}");
    }
    let mut text = 0;
    for y in s.y + 2..s.y + s.height {
        for x in s.x..s.x + s.width {
            let px = d.at(x, y);
            assert!(px == STRIP_ARGB || px == TEXT_ARGB || px == LINE_ARGB, "{x},{y}: {px:08X}");
            text += (px == TEXT_ARGB) as u32;
        }
    }
    assert!(text > 400, "words drawn: {text} pixels");
    for y in 0..l.y {
        for x in 0..W {
            assert_eq!(d.at(x, y), BACKGROUND_ARGB, "nothing above the window changes");
        }
    }
}

#[test]
fn the_note_is_the_same_however_the_frame_damage_cuts_it() {
    let (mut whole, h) = huge_desk();
    whole.compose(whole.all());
    let (mut cut, _) = huge_desk();
    let s = strip(&cut.layer(h), H).unwrap().rect;
    // Odd rectangles over the strip's edges and through its letters.
    let mut y = 0;
    while y < H {
        let mut x = 0;
        while x < W {
            let r = Rect { x, y, width: 37.min(W - x), height: 13.min(H - y) };
            cut.compose(r);
            x += 37;
        }
        y += 13;
    }
    assert!(whole.canvas == cut.canvas, "cut at 37 x 13, the frame differs");
    assert!(s.height > 0);
}

#[test]
fn a_window_over_a_noted_one_covers_its_note() {
    let (mut d, h) = huge_desk();
    let over = d.window(8, 1, (0, 200), (W, H - 200), 0xFF00_FF00);
    d.scene.set_opaque(8, over, true);
    d.look(2, |_| false);
    d.compose(d.all());
    let s = strip(&d.layer(h), H).unwrap().rect;
    assert!(s.y >= 200, "the strip is under the window over it");
    for y in s.y..s.y + s.height {
        for x in 0..W {
            assert_eq!(d.at(x, y), 0xFF00_FF00, "{x},{y}");
        }
    }
}

#[test]
fn an_undrawn_window_is_a_plain_panel_that_says_so_not_a_hole() {
    let mut d = Desk::new(W, H);
    // Its surface holds nothing: every pixel clear, as a new buffer is.
    let h = d.window(7, 1, (100, 50), (300, 200), 0);
    d.look(1, |_| false);
    d.compose(d.all());
    assert_eq!(d.at(150, 100), BACKGROUND_ARGB, "before BLANK_MS it is let be");
    d.look(1 + BLANK_MS, |_| false);
    d.compose(d.all());
    let l = d.layer(h);
    let s = strip(&l, H).unwrap().rect;
    for y in l.y..s.y {
        for x in l.x..l.x + l.width {
            assert_eq!(d.at(x, y), PANEL_ARGB, "{x},{y}");
        }
    }
    assert_eq!(d.at(l.x - 1, l.y), BACKGROUND_ARGB, "nothing past it");
    // It draws: what it drew shows, and the panel and note go.
    d.kernel.register(h, 300, 200, |_, _| APP);
    d.scene.set_opaque(7, h, true);
    let repaint = d.look(2 + BLANK_MS, |_| false);
    assert_eq!(repaint.len(), 1);
    d.compose(repaint[0]);
    for y in (l.y..l.y + l.height).step_by(5) {
        for x in (l.x..l.x + l.width).step_by(5) {
            assert_eq!(d.at(x, y), APP);
        }
    }
}

#[test]
fn a_window_with_no_note_is_composed_exactly_as_before() {
    let mut noted = Desk::new(W, H);
    let mut plain = Desk::new(W, H);
    for d in [&mut noted, &mut plain] {
        let h = d.window(7, 1, (10, 10), (500, 300), 0x8040_8020);
        d.scene.set_opaque(7, h, false);
    }
    noted.look(1, |_| false);
    noted.look(1 + BLANK_MS * 3, |_| false);
    noted.compose(noted.all());
    plain.compose(plain.all());
    assert!(noted.canvas == plain.canvas, "a drawn window that fits says nothing");
}

/// The three notes at once on a 1920 x 1080 canvas, written as a picture
/// to look at: `NOTE_PNG=path cargo test --release window_note_picture`.
#[test]
fn window_note_picture() {
    let Some(path) = std::env::var_os("NOTE_PNG") else { return };
    let mut d = Desk::new(1920, 1080);
    let a = d.window(7, 1, (80, 60), (99_999, 700), 0xFF2A_3F55);
    let b = d.window(8, 1, (1100, 420), (700, 500), 0);
    d.scene.set_opaque(7, a, true);
    d.look(1, |pid| pid == 7);
    d.look(1 + BLANK_MS, |pid| pid == 7);
    d.compose(d.all());
    let _ = b;
    let mut rgb = Vec::with_capacity((1920 * 1080 * 3) as usize);
    for px in &d.canvas {
        rgb.extend([(px >> 16) as u8, (px >> 8) as u8, *px as u8]);
    }
    std::fs::write(&path, crate::tests::hostile::rig::ppm(1920, 1080, &rgb)).expect("written");
}
