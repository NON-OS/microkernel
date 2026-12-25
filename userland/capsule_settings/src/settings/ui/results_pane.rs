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

//! The pane a non-empty query puts on screen: one card listing every matching
//! setting with the section that holds it, so choosing a result navigates there.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{text, Card, Rect, Scrolled};

use crate::settings::state::State;

use super::bytes::as_str;
use super::hover_look::look;
use super::metrics::metrics;
use super::results;
use super::results_geom::{card_h, card_y, row_y};
use super::results_head;
use super::results_row;
use super::row;
use super::target::Target;

pub fn paint(fb: &mut PaintBuffer, state: &State, scroll: u32, view_w: u32, view_h: u32) {
    let m = metrics();
    let (card_x, row_h, px) = (m.pane_pad_x, m.row_h, m.note_px);
    let card_w = view_w.saturating_sub(card_x * 2);
    let query = as_str(state.search.text.as_slice());
    let (n, band) = (results::count(query), results_head::height_for(state));
    results_head::paint(fb, query, n, m.pane_pad_top as i32 - scroll as i32);
    let head = if n == 0 { "No matches" } else { "Matching settings" };
    let at = Rect { x: card_x, y: card_y(band), w: card_w, h: card_h(n) };
    Card::new().title(head).draw(&mut Scrolled::new(fb, scroll), at);
    if n == 0 {
        let top = text::centre_top(row_y(0, band), row_h, px);
        let muted = roles().muted;
        text::left(&mut Scrolled::new(fb, scroll), card_x + m.card_pad_x, top, EMPTY, muted, px);
        return;
    }
    for i in 0..n {
        let sy = row_y(i, band) as i32 - scroll as i32;
        if sy >= view_h as i32 || sy + row_h as i32 <= 0 {
            continue;
        }
        let Some((section, _, label)) = results::at(query, i) else { continue };
        let at = Rect { x: card_x, y: row_y(i, band), w: card_w, h: row_h };
        let look = look(state, |t| t == Target::Result(i), i == state.search.cursor);
        results_row::paint(fb, label, section, scroll, at, look);
        if i + 1 < n {
            row::hairline(fb, scroll, card_x, card_w, row_y(i, band), row_h);
        }
    }
}

const EMPTY: &str = "Try a shorter word, or the name the setting uses.";
