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

//! What a window's frame says of it, drawn by the compositor so no program
//! can leave it out: a strip along the bottom of the window, in the menu
//! bar's colours under a line of the warning colour, with each note
//! (state/scene/watch.rs) in plain words, wrapped at spaces to the window's
//! width. A window that has drawn nothing shows a plain panel under it, not
//! a hole a click goes into unseen. The strip is drawn with the window, so
//! a window over it covers it as it covers the window; it sits at the
//! bottom so the program's own title bar and close button stay where they
//! were. The letters are the toolkit's 8 by 8 glyphs, at two to four times
//! their size as the screen is tall, smaller only when the window is too
//! narrow for its longest word.

use super::note_font::glyph::glyph_for_ascii;
use crate::state::damage::Rect;
use crate::state::scene::{Layer, BLANK, FLOOD, HUGE};
use crate::sw_blitter::{fill_rect, Surface};

/// The menu bar's colour, made opaque (indicator_band.rs BAND_ARGB).
pub const STRIP_ARGB: u32 = 0xFF04_080C;
/// The shell's WARN token.
pub const LINE_ARGB: u32 = 0xFFE8_B75C;
/// The shell's TEXT token.
pub const TEXT_ARGB: u32 = 0xFFE6_F1F6;
/// What stands in for a window that has drawn nothing.
pub const PANEL_ARGB: u32 = 0xFF18_2129;

/// The most bytes of words and the most rows they wrap to.
const TEXT_MAX: usize = 320;
const ROWS_MAX: usize = 48;
/// A row's height in glyph pixels: the 8 of a letter and room between.
const LINE: u32 = 12;

/// The words of `l`'s notes, one paragraph each, and where each ends.
pub struct Words {
    pub text: [u8; TEXT_MAX],
    pub len: usize,
    pub ends: [usize; 3],
    pub count: usize,
}

impl Words {
    pub fn of(l: &Layer) -> Words {
        let mut w = Words { text: [0; TEXT_MAX], len: 0, ends: [0; 3], count: 0 };
        let notes = l.watch.notes;
        if notes & HUGE != 0 {
            let (aw, ah) = l.watch.asked;
            w.put(b"This window asked to be ");
            w.size(aw, ah);
            w.put(b". It is shown cut to ");
            w.size(l.width, l.height);
            w.put(b".");
            w.end();
        }
        if notes & BLANK != 0 {
            w.put(b"This program has drawn nothing in its window. ");
            w.put(b"Ctrl+Alt+Esc opens Processes to end it.");
            w.end();
        }
        if notes & FLOOD != 0 {
            w.put(b"This program sends updates faster than the screen can show them. ");
            w.put(b"It is drawn once a frame.");
            w.end();
        }
        w
    }

    fn put(&mut self, s: &[u8]) {
        let n = s.len().min(TEXT_MAX - self.len);
        self.text[self.len..self.len + n].copy_from_slice(&s[..n]);
        self.len += n;
    }

    fn size(&mut self, w: u32, h: u32) {
        self.number(w);
        self.put(b" x ");
        self.number(h);
    }

    fn number(&mut self, mut v: u32) {
        let mut digits = [0u8; 10];
        let mut n = 0;
        loop {
            digits[n] = b'0' + (v % 10) as u8;
            (v, n) = (v / 10, n + 1);
            if v == 0 {
                break;
            }
        }
        digits[..n].reverse();
        self.put(&digits[..n]);
    }

    fn end(&mut self) {
        self.ends[self.count] = self.len;
        self.count += 1;
    }
}

/// The glyph scale for a canvas `h` tall.
pub fn scale(h: u32) -> u32 {
    (h / 540).clamp(2, 4)
}

/// The rows the words wrap to, `cols` letters across: each a range of
/// `text`, broken at spaces, a word longer than a row broken inside it.
pub fn rows(words: &Words, cols: usize, out: &mut [(usize, usize); ROWS_MAX]) -> usize {
    let cols = cols.max(1);
    let mut n = 0;
    for i in 0..words.count {
        let from = if i == 0 { 0 } else { words.ends[i - 1] };
        let end = words.ends[i];
        let mut at = from;
        while at < end && n < ROWS_MAX {
            while at < end && words.text[at] == b' ' {
                at += 1;
            }
            if at == end {
                break;
            }
            let mut stop = (at + cols).min(end);
            if stop < end && words.text[stop] != b' ' {
                if let Some(space) = words.text[at..stop].iter().rposition(|&c| c == b' ') {
                    stop = at + space;
                }
            }
            let mut last = stop;
            while last > at && words.text[last - 1] == b' ' {
                last -= 1;
            }
            out[n] = (at, last);
            n += 1;
            at = stop;
        }
    }
    n
}

/// The longest word of `words`, in letters.
fn longest(words: &Words) -> usize {
    words.text[..words.len].split(|&c| c == b' ').map(|w| w.len()).max().unwrap_or(0)
}

/// How the strip of `l` lies on a canvas `canvas_h` tall: its rectangle,
/// the glyph scale and the rows. None when `l` has no notes.
pub struct Strip {
    pub rect: Rect,
    pub k: u32,
    pub rows: [(usize, usize); ROWS_MAX],
    pub count: usize,
    pub words: Words,
}

pub fn strip(l: &Layer, canvas_h: u32) -> Option<Strip> {
    if l.watch.notes == 0 || l.width == 0 || l.height == 0 {
        return None;
    }
    let words = Words::of(l);
    let mut k = scale(canvas_h);
    while k > 1 && (longest(&words) as u32 * 8 + 6) * k > l.width {
        k -= 1;
    }
    let pad = 3 * k;
    let cols = (l.width.saturating_sub(2 * pad) / (8 * k)) as usize;
    let mut rows_at = [(0, 0); ROWS_MAX];
    let count = rows(&words, cols, &mut rows_at);
    let tall = (k + 2 * pad + count as u32 * LINE * k).min(l.height);
    let rect = Rect { x: l.x, y: l.y + l.height - tall, width: l.width, height: tall };
    Some(Strip { rect, k, rows: rows_at, count, words })
}

/// Draw `l`'s strip on `dst` inside `clip`; a blank window's panel first.
pub fn draw(dst: Surface, l: &Layer, clip: Rect) {
    let on = Rect { x: l.x, y: l.y, width: l.width, height: l.height };
    if l.watch.notes & BLANK != 0 {
        if let Some(r) = on.intersect(clip) {
            fill_rect(dst, r, PANEL_ARGB);
        }
    }
    let Some(s) = strip(l, dst.height) else { return };
    let Some(inside) = s.rect.intersect(clip) else { return };
    fill_rect(dst, inside, STRIP_ARGB);
    let k = s.k;
    let line = Rect { x: s.rect.x, y: s.rect.y, width: s.rect.width, height: k };
    if let Some(r) = line.intersect(inside) {
        fill_rect(dst, r, LINE_ARGB);
    }
    let pad = 3 * k;
    for (i, &(from, to)) in s.rows[..s.count].iter().enumerate() {
        let y = s.rect.y + k + pad + i as u32 * LINE * k;
        for (j, &c) in s.words.text[from..to].iter().enumerate() {
            let x = s.rect.x + pad + j as u32 * 8 * k;
            letter(dst, c, (x, y), k, inside);
        }
    }
}

/// Letter `c` at (x, y), each of its pixels `k` by `k`, inside `clip`.
fn letter(dst: Surface, c: u8, (x, y): (u32, u32), k: u32, clip: Rect) {
    let g = glyph_for_ascii(c);
    for gy in 0..g.height as u32 {
        let bits = g.rows[gy as usize];
        for gx in (0..g.width as u32).filter(|gx| bits >> (7 - gx) & 1 == 1) {
            let px = Rect { x: x + gx * k, y: y + gy * k, width: k, height: k };
            if let Some(r) = px.intersect(clip) {
                fill_rect(dst, r, TEXT_ARGB);
            }
        }
    }
}
