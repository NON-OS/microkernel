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

//! The left pane: its header or the search field, then the chats.

use nonos_app_skeleton::PaintBuffer;

use super::bubble::width;
use super::hit::{foot, rows};
use super::metrics::{small_px, title_px, HEADER_H, PAD, ROW_H};
use super::paint_field::{field, Field};
use super::paint_row::{row, Row};
use super::view::View;
use crate::model::focus::Focus;

const SEARCH_HINT: &str = "ctrl+k search";

fn header(fb: &mut PaintBuffer, v: &View, w: u32) {
    let (m, c, model) = (v.m, &v.c, v.model);
    let pad = m.px(PAD);
    if model.focus == Focus::Search {
        let f = Field { x: pad, y: m.px(10), w: w - 2 * pad, h: m.px(34), focused: true };
        field(fb, &f, &model.search, "search chats", m, c);
        return;
    }
    fb.text_ttf(pad as i32, m.px(15) as i32, "Chats", c.text, title_px());
    let hint_x = w.saturating_sub(pad + width(SEARCH_HINT, small_px()));
    fb.text_ttf(hint_x as i32, m.px(20) as i32, SEARCH_HINT, c.muted, small_px());
}

pub fn list(fb: &mut PaintBuffer, v: &View, w: u32, h: u32) {
    let (m, c, model) = (v.m, &v.c, v.model);
    fb.fill_rect(0, 0, w, h, c.pane);
    header(fb, v, w);
    let top = m.px(HEADER_H);
    fb.fill_rect(0, top - 1, w, 1, c.rule);
    let here = model.selected.and_then(|s| model.find(s));
    for (i, y) in rows(model, m, w, h) {
        let r = Row { x: 0, y, w, h: m.px(ROW_H), selected: Some(i) == here };
        row(fb, &r, &model.chats[i], m, c);
    }
    let f = foot(m, w, h);
    fb.fill_rect(0, f.band, w, h - f.band, c.pane);
    for (n, line) in f.lines.iter().enumerate() {
        let y = f.y + n as u32 * f.line_h;
        fb.text_ttf(m.px(PAD) as i32, y as i32, line, c.muted, small_px());
    }
    if model.visible().is_empty() {
        let says = if model.chats.is_empty() { "no chats yet" } else { "no chat matches" };
        fb.text_ttf(m.px(PAD) as i32, (top + m.px(PAD)) as i32, says, c.muted, small_px() + 1.0);
    }
}
