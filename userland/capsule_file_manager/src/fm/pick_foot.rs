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

//! The footer while a pick waits: the words of pick.rs, cut to the room
//! left, and its two buttons at the right end of the band. Paint and the
//! click test both lay it out here, so a click lands on what was drawn.

extern crate alloc;

use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{draw, text, Button, Kind, Rect, Separator};

use super::layout::{font, hair, metrics, px, FOOT_PX};
use super::pick::{label, words, Act};
use super::state::State;

const GAP: u32 = 10;

/// The words as they fit, where they start, and each button with its rect,
/// for a window `w` by `h`.
pub struct Foot {
    pub words: String,
    pub x: u32,
    pub y: u32,
    pub buttons: [(Act, Rect); 2],
}

pub fn foot(state: &State, w: u32, h: u32) -> Option<Foot> {
    let (said, acts) = words(state)?;
    let (m, gap) = (metrics(), px(GAP));
    let band_y = h.saturating_sub(m.footer_h);
    let bh = Button::height().min(m.footer_h);
    let by = band_y + m.footer_h.saturating_sub(bh) / 2;
    let mut right = w.saturating_sub(m.pad_x);
    let mut buttons = [(acts[0], Rect::default()), (acts[1], Rect::default())];
    for slot in buttons.iter_mut().rev() {
        let bw = Button::new(label(slot.0)).size().0;
        let x = right.saturating_sub(bw);
        slot.1 = Rect { x, y: by, w: bw, h: bh };
        right = x.saturating_sub(gap);
    }
    let x = m.sidebar_w + m.pad_x;
    let room = right.saturating_sub(x);
    let words = text::truncate(&said, room, font(FOOT_PX));
    let line = line_height(font(FOOT_PX)).max(0) as u32;
    Some(Foot { words, x, y: band_y + m.footer_h.saturating_sub(line) / 2, buttons })
}

/// The footer of a pick drawn; false when no pick waits.
pub fn paint_pick_foot(state: &State, fb: &mut PaintBuffer) -> bool {
    let Some(f) = foot(state, fb.width, fb.height) else { return false };
    let (r, m) = (roles(), metrics());
    let y = fb.height.saturating_sub(m.footer_h);
    let band = Rect { x: m.sidebar_w, y, w: fb.width.saturating_sub(m.sidebar_w), h: m.footer_h };
    draw::fill(fb, band, r.sunken);
    Separator::new().draw(fb, Rect { h: hair(), ..band });
    let _ = fb.text_ttf(f.x as i32, f.y as i32, f.words.as_str(), r.text.argb(), font(FOOT_PX));
    for (i, (act, at)) in f.buttons.iter().enumerate() {
        let kind = if i == 0 { Kind::Primary } else { Kind::Secondary };
        Button::new(label(*act)).kind(kind).draw(fb, *at);
    }
    true
}

/// The button under `(x, y)`, while a pick waits.
pub fn button_at(state: &State, x: i32, y: i32) -> Option<Act> {
    let f = foot(state, state.win_w, state.win_h)?;
    let inside = |r: &Rect| {
        x >= r.x as i32 && y >= r.y as i32 && x < (r.x + r.w) as i32 && y < (r.y + r.h) as i32
    };
    f.buttons.iter().find(|(_, r)| inside(r)).map(|(a, _)| *a)
}
