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
//! Connecting through someone's link (model/connect.rs): what to do, the
//! field the link goes in, and why a link was refused when it was.

use nonos_app_skeleton::PaintBuffer;

use super::fit::wrap;
use super::metrics::{BODY_PX, COMPOSE_H, HEADER_H, PAD, SMALL_PX, TITLE_PX};
use super::paint_field::{field, Field};
use super::view::{Span, View};

pub fn connect(fb: &mut PaintBuffer, v: &View, s: Span, h: u32) {
    let (m, c, model) = (v.m, &v.c, v.model);
    let (x, mut y) = (s.x + m.px(PAD) * 2, m.px(HEADER_H));
    let w = s.w.saturating_sub(4 * m.px(PAD));
    fb.fill_rect(s.x, 0, s.w, h, c.ground);
    fb.text_ttf(x as i32, y as i32, "Connect with a link", c.text, TITLE_PX);
    y += m.px(34);
    let note = "Paste the link someone sent you with Ctrl+V, then press Enter.";
    fb.text_ttf(x as i32, y as i32, note, c.muted, BODY_PX);
    y += m.px(30);
    field(fb, &Field { x, y, w, h: m.px(COMPOSE_H), focused: true }, &model.link, "link", m, c);
    y += m.px(COMPOSE_H) + m.px(14);
    let notice = model.notice.as_str();
    for line in wrap(notice, SMALL_PX, s.w.saturating_sub(4 * m.px(PAD)))
        .iter()
        .filter(|_| !notice.is_empty())
    {
        fb.text_ttf(x as i32, y as i32, line, c.muted, SMALL_PX);
        y += m.px(16);
    }
    y += m.px(22);
    fb.text_ttf(x as i32, y as i32, "Esc goes back without connecting", c.muted, SMALL_PX);
}
