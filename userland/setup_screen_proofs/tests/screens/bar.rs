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

//! The selected row holds all of its own text, and no other row's.

use setup_screen_proofs::render::canvas::Canvas;
use setup_screen_proofs::render::layout::{layout, Layout};
use setup_screen_proofs::render::theme::{BAR, FG, HINT, ON_BAR};
use setup_screen_proofs::render::widgets::rows::{Row, Rows};
use setup_screen_proofs::render::widgets::scroll;

/// Nothing setup draws is this colour.
const BEHIND: u32 = 0xFFFF_00FF;

const ROWS: [Row; 3] = [
    Row { name: b"First", about: b"", value: b"One", help: b"", shut: false },
    Row {
        name: b"Second, jumping",
        about: b"",
        value: b"Two",
        help: b"Help long enough that it cannot stand on one line of the column whatever the canvas is, so that the bar has to grow to hold what it says, gypsy jumping and all.",
        shut: false,
    },
    Row { name: b"Third", about: b"", value: b"Three", help: b"Short help", shut: true },
];

struct Drawn {
    px: Vec<u32>,
    l: Layout,
    end: u32,
}

fn drawn(w: u32, h: u32, open: bool, sel: usize) -> Drawn {
    let l = layout(w, h);
    let mut px = vec![BEHIND; (w * h) as usize];
    let mut cv = Canvas::new(&mut px, w as usize, l);
    let end = Rows { open, ..Rows::column(&l) }.draw(&mut cv, &ROWS, sel);
    Drawn { px, l, end }
}

#[test]
fn the_bar_holds_its_text_and_only_its_text() {
    for (w, h) in [(1280, 720), (1366, 768), (1920, 1080), (3840, 2160)] {
        for (open, sel) in [(false, 0), (false, 1), (false, 2), (true, 0), (true, 1), (true, 2)] {
            let Drawn { px, l, end } = drawn(w, h, open, sel);
            let place = Rows { open, ..Rows::column(&l) };
            let top: u32 =
                l.body_y + ROWS[..sel].iter().map(|r| place.height(&l, r, false)).sum::<u32>();
            let bottom = top + place.height(&l, &ROWS[sel], true);
            let (left, right) = (l.col_x - l.reach, l.col_x + l.col_w + l.reach);
            let at = format!("{w}x{h}, open {open}, row {sel}");
            let mut dark = vec![0u32; h as usize];
            for (i, &p) in px.iter().enumerate() {
                let (x, y) = (i as u32 % w, i as u32 / w);
                let inside = (left..right).contains(&x) && (top..bottom).contains(&y);
                if inside {
                    assert!(p != BEHIND && p != FG && p != HINT, "{at}: ({x}, {y})");
                    dark[y as usize] += u32::from(p == ON_BAR);
                } else {
                    assert!(p != ON_BAR && p != BAR, "{at}: text of the bar at ({x}, {y})");
                }
            }
            // One band of dark rows for each line of text the bar must hold.
            let bands = (1..h as usize).filter(|&y| dark[y] > 0 && dark[y - 1] == 0).count();
            let lines = if ROWS[sel].help.is_empty() { 1 } else { 2 };
            assert!(bands >= lines, "{at}: {bands} lines of text on the bar");
            assert!(end >= bottom, "{at}");
        }
    }
}

/// A list too long for its room keeps the selected row, whole, in view.
#[test]
fn a_long_list_keeps_the_selected_row_in_view() {
    let rows = [ROWS[1]; 22];
    for (w, h) in [(1280, 720), (1920, 1080)] {
        let l = layout(w, h);
        let at = Rows { row_h: l.tight_h, ..Rows::column(&l) };
        for room in [l.px(200), l.px(400), l.body_end - l.body_y] {
            for sel in 0..rows.len() {
                let mut px = vec![BEHIND; (w * h) as usize];
                let mut cv = Canvas::new(&mut px, w as usize, l);
                let shown = scroll::draw(&mut cv, &at, &rows, sel, room);
                assert!((shown.first..shown.first + shown.rows).contains(&sel), "{w}x{h} {sel}");
                assert!(shown.end <= l.body_y + room, "{w}x{h}, row {sel}: past its room");
                assert!(px.contains(&BAR));
            }
        }
    }
}
