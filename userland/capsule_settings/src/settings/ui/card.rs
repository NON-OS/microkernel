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

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{text, Card, Pill, Rect, Scrolled, Tone as Look};

use crate::settings::schema::rows::{Block, Tone};
use crate::settings::state::State;

use super::card_pill::block_pill;
use super::metrics::metrics;
use super::note_wrap::{lines, note_w};

/// Draws block `b`'s card, head included, at `at` in content coordinates.
/// The note breaks between words to the card's width, under the title, in
/// the lines the walker sized the head by.
pub fn paint(fb: &mut PaintBuffer, state: &State, b: &Block, scroll: u32, at: Rect) {
    let fb = &mut Scrolled::new(fb, scroll);
    Card::new().title(b.title).draw(fb, at);
    let Some(note) = b.note else { return };
    let (m, muted) = (metrics(), roles().muted);
    let lh = line_height(m.body_px).max(0) as u32;
    let title_y = at.y + m.card_head_h.saturating_sub(lh) / 2;
    let mut top = (title_y + lh + m.head_line_gap) as i32;
    lines(note, note_w(state.win_w), |line| {
        text::left(fb, at.x + m.card_pad_x, top, line, muted, m.note_px);
        top += line_height(m.note_px);
    });
}

pub fn paint_pill(fb: &mut PaintBuffer, state: &State, b: &Block, x: u32, screen_y: i32, w: u32) {
    let Some((label, tone)) = block_pill(state, b) else { return };
    let m = metrics();
    let pill_y = screen_y + ((m.card_head_h - m.pill_h) / 2) as i32;
    if pill_y >= 0 {
        let pill = Pill::new(label.as_str()).tone(look(tone)).dot();
        let (pw, right) = (pill.size().0, x + w - m.card_pad_x);
        pill.draw(fb, Rect { x: right.saturating_sub(pw), y: pill_y as u32, w: pw, h: m.pill_h });
    }
}

/// The toolkit tone a block's status reads in; idle is the plain, muted one.
fn look(tone: Tone) -> Look {
    match tone {
        Tone::Ok => Look::Ok,
        Tone::Warn => Look::Warn,
        Tone::Idle => Look::Plain,
    }
}
