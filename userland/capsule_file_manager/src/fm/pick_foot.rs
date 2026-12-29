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

//! The footer while a pick waits: the words of pick.rs and its two buttons.
//! Words that fit beside the buttons share their line; longer words wrap
//! over the band's whole width with the buttons on a row under them, the
//! band growing up over the list, so a file the question names is named
//! whole. Where even that leaves no room under the header, the words are
//! cut and the button that says yes is not offered. Paint and the click
//! test both lay it out here, so a click lands on what was drawn.

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{draw, text, Button, Kind, Rect, Separator};

use super::layout::{font, hair, metrics, px, FOOT_PX};
use super::pick::{label, words, Act};
use super::state::State;

const GAP: u32 = 10;

/// The band's top, the lines of words as drawn and where they start, and
/// each button offered with its rect, for a window `w` by `h`.
pub struct Foot {
    pub top: u32,
    pub lines: Vec<String>,
    pub x: u32,
    pub y: u32,
    pub buttons: Vec<(Act, Rect)>,
}

pub fn foot(state: &State, w: u32, h: u32) -> Option<Foot> {
    let (said, acts) = words(state)?;
    let (m, gap, size) = (metrics(), px(GAP), font(FOOT_PX));
    let line = line_height(size).max(0) as u32;
    let bh = Button::height().min(m.footer_h);
    let both = acts.map(|a| (a, Button::new(label(a)).size().0));
    let x = m.sidebar_w + m.pad_x;
    let end = w.saturating_sub(m.pad_x);
    // The buttons right-aligned on the row at `by`, and the room left of them.
    let row = |by: u32, acts: &[(Act, u32)]| {
        let mut right = end;
        let mut out: Vec<(Act, Rect)> = Vec::new();
        for &(act, bw) in acts.iter().rev() {
            let bx = right.saturating_sub(bw);
            out.insert(0, (act, Rect { x: bx, y: by, w: bw, h: bh }));
            right = bx.saturating_sub(gap);
        }
        (out, right)
    };
    let band_y = h.saturating_sub(m.footer_h);
    let by = band_y + m.footer_h.saturating_sub(bh) / 2;
    let ly = band_y + m.footer_h.saturating_sub(line) / 2;
    let (beside, right) = row(by, &both);
    if text::width(&said, size) <= right.saturating_sub(x) {
        let lines = Vec::from([said]);
        return Some(Foot { top: band_y, lines, x, y: ly, buttons: beside });
    }
    let spans = text::wrap_hard(&said, end.saturating_sub(x), size);
    let pad = m.footer_h.saturating_sub(line) / 2;
    // Both buttons on one row where they fit the band, else one over the other.
    let side = both[0].1 + gap + both[1].1 <= end.saturating_sub(x);
    let rows = if side { 1 } else { 2 };
    let tall = pad + spans.len() as u32 * line + rows * (gap + bh) + pad;
    if let Some(top) = h.checked_sub(tall).filter(|t| *t >= m.header_h) {
        let lines = spans.iter().map(|&(a, b)| String::from(&said[a..b])).collect();
        let first = top + pad + spans.len() as u32 * line + gap;
        let buttons = match side {
            true => row(first, &both).0,
            false => both
                .iter()
                .enumerate()
                .flat_map(|(i, b)| row(first + i as u32 * (bh + gap), &[*b]).0)
                .collect(),
        };
        return Some(Foot { top, lines, x, y: top + pad, buttons });
    }
    let (buttons, right) = row(by, &both[1..]);
    let lines = Vec::from([text::truncate(&said, right.saturating_sub(x), size)]);
    Some(Foot { top: band_y, lines, x, y: ly, buttons })
}

/// The footer of a pick drawn; false when no pick waits.
pub fn paint_pick_foot(state: &State, fb: &mut PaintBuffer) -> bool {
    let Some(f) = foot(state, fb.width, fb.height) else { return false };
    let (r, m, size) = (roles(), metrics(), font(FOOT_PX));
    let w = fb.width.saturating_sub(m.sidebar_w);
    let band = Rect { x: m.sidebar_w, y: f.top, w, h: fb.height.saturating_sub(f.top) };
    draw::fill(fb, band, r.sunken);
    Separator::new().draw(fb, Rect { h: hair(), ..band });
    let line = line_height(size).max(0) as u32;
    for (i, words) in f.lines.iter().enumerate() {
        let y = f.y + i as u32 * line;
        let _ = fb.text_ttf(f.x as i32, y as i32, words.as_str(), r.text.argb(), size);
    }
    let first = f.buttons.len() == 2;
    for (i, (act, at)) in f.buttons.iter().enumerate() {
        let kind = if i == 0 && first { Kind::Primary } else { Kind::Secondary };
        Button::new(label(*act)).kind(kind).draw(fb, *at);
    }
    true
}

/// Whether the footer of the pick that waits offers `act`: a question whose
/// words are not drawn whole is never answered yes.
pub fn offers(state: &State, act: Act) -> bool {
    foot(state, state.win_w, state.win_h).is_some_and(|f| f.buttons.iter().any(|(a, _)| *a == act))
}

/// Whether `(x, y)` lies on the footer of the pick that waits, which takes
/// every click there: nothing under it is pressed.
pub fn covers(state: &State, x: i32, y: i32) -> bool {
    let Some(f) = foot(state, state.win_w, state.win_h) else { return false };
    x >= metrics().sidebar_w as i32 && y >= f.top as i32
}

/// The button under `(x, y)`, while a pick waits.
pub fn button_at(state: &State, x: i32, y: i32) -> Option<Act> {
    let f = foot(state, state.win_w, state.win_h)?;
    let inside = |r: &Rect| {
        x >= r.x as i32 && y >= r.y as i32 && x < (r.x + r.w) as i32 && y < (r.y + r.h) as i32
    };
    f.buttons.iter().find(|(_, r)| inside(r)).map(|(a, _)| *a)
}
