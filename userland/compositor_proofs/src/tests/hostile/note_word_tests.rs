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

//! The words a window's frame says (frame_pacer/window_note.rs): each note
//! in a sentence, the asked and shown sizes in figures, wrapped at spaces
//! to the window's width with no word lost or cut while it fits, the strip
//! inside the window, and every letter one the toolkit's glyphs draw.

use crate::frame_pacer::note_font::glyph::glyph_for_ascii;
use crate::frame_pacer::window_note::{rows, scale, strip, Words};
use crate::scene::{Layer, Watch, BLANK, FLOOD, HUGE};

fn noted(notes: u8, w: u32, h: u32, asked: (u32, u32)) -> Layer {
    let watch = Watch { asked, notes, ..Watch::default() };
    Layer {
        width: w,
        height: h,
        in_use: true,
        keyed: true,
        window_id: 1,
        watch,
        ..Layer::default()
    }
}

fn text(w: &Words) -> String {
    String::from_utf8(w.text[..w.len].to_vec()).expect("ascii")
}

#[test]
fn each_note_is_a_plain_sentence_and_a_huge_window_gives_both_sizes() {
    let w = Words::of(&noted(HUGE, 1920, 1080, (40_000, 4_294_967_295)));
    assert_eq!(w.count, 1);
    assert_eq!(
        text(&w),
        "This window asked to be 40000 x 4294967295. It is shown cut to 1920 x 1080."
    );
    let w = Words::of(&noted(BLANK, 10, 10, (10, 10)));
    assert_eq!(
        text(&w),
        "This program has drawn nothing in its window. Ctrl+Alt+Esc opens Processes to end it."
    );
    let w = Words::of(&noted(FLOOD, 10, 10, (10, 10)));
    assert!(text(&w).starts_with("This program sends updates faster than the screen can show"));
    let all = Words::of(&noted(HUGE | BLANK | FLOOD, 10, 10, (0, 0)));
    assert_eq!(all.count, 3, "one paragraph a note");
    assert_eq!(Words::of(&noted(0, 10, 10, (0, 0))).count, 0);
    let zero = Words::of(&noted(HUGE, 0, 0, (0, 0)));
    assert!(text(&zero).contains("0 x 0"));
}

#[test]
fn every_letter_said_has_a_glyph_of_its_own() {
    let unknown = glyph_for_ascii(0x01).rows;
    let all = Words::of(&noted(HUGE | BLANK | FLOOD, 1, 1, (1_234_567_890, 9)));
    for &c in &all.text[..all.len] {
        assert!(
            c == b' ' || glyph_for_ascii(c).rows != unknown,
            "{:?} draws as unknown",
            c as char
        );
    }
}

#[test]
fn rows_break_at_spaces_and_lose_no_word_at_every_width() {
    let all = Words::of(&noted(HUGE | BLANK | FLOOD, 640, 480, (99_999, 88_888)));
    let longest = text(&all).split(' ').map(str::len).max().unwrap();
    for cols in longest..120 {
        let mut out = [(0, 0); 48];
        let n = rows(&all, cols, &mut out);
        let mut said = Vec::new();
        for &(a, b) in &out[..n] {
            let row = &all.text[a..b];
            assert!(row.len() <= cols, "cols {cols}: a row past the width");
            assert!(row.first() != Some(&b' ') && row.last() != Some(&b' '));
            said.extend(row.split(|&c| c == b' ').map(|w| w.to_vec()));
        }
        let mut words: Vec<Vec<u8>> = Vec::new();
        for i in 0..all.count {
            let from = if i == 0 { 0 } else { all.ends[i - 1] };
            let p = &all.text[from..all.ends[i]];
            words.extend(p.split(|&c| c == b' ').filter(|w| !w.is_empty()).map(|w| w.to_vec()));
        }
        assert_eq!(said, words, "cols {cols}: every word once, in order, whole");
    }
}

#[test]
fn a_word_longer_than_the_row_is_broken_inside_it_and_nothing_is_lost() {
    let all = Words::of(&noted(HUGE, 7, 7, (1_234_567_890, 1_234_567_890)));
    for cols in 1..8 {
        let mut out = [(0, 0); 48];
        let n = rows(&all, cols, &mut out);
        let joined: Vec<u8> = out[..n].iter().flat_map(|&(a, b)| all.text[a..b].to_vec()).collect();
        let letters: Vec<u8> = all.text[..all.len].iter().copied().filter(|&c| c != b' ').collect();
        let got: Vec<u8> = joined.into_iter().filter(|&c| c != b' ').collect();
        // At one column only the first 48 rows fit: what is shown is in order.
        assert!(letters.starts_with(&got), "cols {cols}");
        assert!(out[..n].iter().all(|&(a, b)| b - a <= cols));
    }
}

#[test]
fn the_strip_lies_inside_its_window_at_every_size_and_grows_with_the_screen() {
    assert_eq!((scale(768), scale(1080), scale(2160), scale(4320)), (2, 2, 4, 4));
    for (w, h) in [(1, 1), (16, 16), (60, 400), (200, 30), (640, 480), (1920, 1080), (3840, 2160)] {
        for canvas in [768, 1080, 2160] {
            let l = Layer { x: 5, y: 9, ..noted(HUGE | BLANK | FLOOD, w, h, (99_999, 99_999)) };
            let s = strip(&l, canvas).expect("noted");
            let r = s.rect;
            assert!(r.x == l.x && r.width == l.width, "{w}x{h}: the window's width");
            assert!(r.y >= l.y && r.y + r.height == l.y + l.height, "{w}x{h}: its bottom");
            assert!(s.k >= 1 && s.k <= scale(canvas));
        }
    }
    let wide = strip(&noted(FLOOD, 1920, 600, (1, 1)), 2160).unwrap();
    let narrow = strip(&noted(FLOOD, 240, 600, (1, 1)), 2160).unwrap();
    assert_eq!(wide.k, 4);
    assert!(narrow.k < 4, "a narrow window takes smaller letters before cutting a word");
    assert!(strip(&noted(0, 100, 100, (1, 1)), 1080).is_none());
}
