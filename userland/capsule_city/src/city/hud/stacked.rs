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

//! A panel's words laid in lines that wrap to its width, for a panel too
//! narrow for its columns: in a small window or at a large Text size, where
//! the proofs and the receipt ran their columns past the panel and the panel
//! past the window.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::text::wrap;

use super::style::{body, dot, glass, ink, margin, muted, off, pad, px, small};

/// One line: its indent and drop from the panel's first line, its words and
/// colour, and the dot before it, if any.
struct Line {
    dx: i32,
    dy: i32,
    text: String,
    colour: u32,
    dot: Option<u32>,
    /// Whether a sheet may start here: at the first line of a paragraph that
    /// is not indented under the one before, so a row's lines keep together.
    starts: bool,
}

/// Lines laid down a panel `room` wide.
pub struct Stacked {
    room: u32,
    lines: Vec<Line>,
    dy: i32,
}

/// The drop from one line of small type to the next, logical pixels.
const LINE: i32 = 18;
/// The indent of the words after a dot, logical pixels.
const AFTER_DOT: i32 = 14;

impl Stacked {
    pub fn new(room: u32, top: i32) -> Self {
        Stacked { room, lines: Vec::new(), dy: off(top) }
    }

    /// `text` wrapped at `dx` in `colour`, the dot `dot` before its first line.
    pub fn para(&mut self, dx: i32, text: &str, colour: u32, dot: Option<u32>) {
        let lead = dx == 0;
        let dx = if dot.is_some() { dx + off(AFTER_DOT) } else { dx };
        let room = self.room.saturating_sub(dx.max(0) as u32);
        for (i, (s, e)) in wrap(text, room, small()).into_iter().enumerate() {
            let (dot, starts) = (dot.filter(|_| i == 0), lead && i == 0);
            let text = String::from(text[s..e].trim());
            self.lines.push(Line { dx, dy: self.dy, text, colour, dot, starts });
            self.dy += off(LINE);
        }
    }

    /// A gap of `logical` pixels.
    pub fn gap(&mut self, logical: i32) {
        self.dy += off(logical);
    }

    /// The lines in sheets each no taller than `room`: their first and end.
    pub fn sheets(&self, room: u32) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut from = 0;
        for (i, l) in self.lines.iter().enumerate() {
            let top = self.lines[from].dy;
            if i > from && (l.dy + off(LINE) - top) as u32 > room {
                // Back to where the row this line is part of starts.
                let start = (from + 1..=i).rev().find(|&j| self.lines[j].starts).unwrap_or(i);
                out.push((from, start));
                from = start;
            }
        }
        out.push((from, self.lines.len()));
        out
    }

    /// How far the lines of the sheet `(from, to)` run down, from the top of
    /// its first.
    pub fn height(&self, (from, to): (usize, usize)) -> u32 {
        match (self.lines.get(from), to.checked_sub(1).and_then(|l| self.lines.get(l))) {
            (Some(a), Some(b)) => (b.dy + off(LINE) - a.dy).max(0) as u32,
            _ => 0,
        }
    }

    /// The sheet `(from, to)` drawn, its first line `top` logical pixels under
    /// (lx, ly).
    pub fn paint(
        &self,
        fb: &mut PaintBuffer,
        (lx, ly): (i32, i32),
        top: i32,
        (from, to): (usize, usize),
    ) {
        let Some(first) = self.lines.get(from) else { return };
        let shift = off(top) - first.dy;
        for l in &self.lines[from..to.min(self.lines.len())] {
            let (x, y) = (lx + l.dx, ly + l.dy + shift);
            if let Some(c) = l.dot {
                dot(fb, (x - off(AFTER_DOT)).max(0) as u32, y as u32 + px(6), c);
            }
            fb.text_ttf(x, y, &l.text, l.colour, small());
        }
    }
}

/// A panel `w` wide headed `head` (its title, and what stands beside it),
/// holding `lines`; where the window holds not all of them, the sheet `sheet`
/// of them (counted round the sheets there are) and a line saying which.
pub fn sheet_panel(fb: &mut PaintBuffer, w: u32, head: (&str, &str), lines: &Stacked, sheet: i32) {
    let floor = fb.height.saturating_sub(margin() + px(super::keys::band(fb.width)));
    let fixed = 2 * pad() + px(30) + px(LINE as u32 + 8);
    let sheets = lines.sheets(floor.saturating_sub(margin() + fixed));
    let at = sheet.rem_euclid(sheets.len() as i32) as usize;
    let span = sheets[at];
    let note = (sheets.len() > 1).then(|| note(at, sheets.len(), w.saturating_sub(2 * pad())));
    let tail = if note.is_some() { px(LINE as u32 + 8) } else { 0 };
    let h = 2 * pad() + px(30) + lines.height(span) + tail;
    let x = fb.width.saturating_sub(w) / 2;
    let y = (fb.height.saturating_sub(h) / 2).min(floor.saturating_sub(h)).max(margin());
    glass(fb, x, y, w, h);
    let (lx, ly) = ((x + pad()) as i32, (y + pad()) as i32);
    fb.text_ttf(lx, ly, head.0, ink(), body());
    fb.text_ttf(lx + off(80), ly + off(2), head.1, muted(), small());
    lines.paint(fb, (lx, ly), 30, span);
    if let Some(note) = note {
        let ny = ly + off(30) + lines.height(span) as i32 + off(8);
        fb.text_ttf(lx, ny, &note, muted(), small());
    }
}

/// Which sheet is shown, in words that fit `room`.
fn note(at: usize, of: usize, room: u32) -> String {
    let long = alloc::format!("Sheet {} of {of}: Page Down shows the next", at + 1);
    match nonos_toolkit::paint::measure_ttf(&long, small()).max(0) as u32 <= room {
        true => long,
        false => alloc::format!("Sheet {} of {of}", at + 1),
    }
}
