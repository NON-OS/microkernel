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

//! The right pane's header: the open chat's name, what carries the frames,
//! and under it the last thing the core said that is not a message, wrapped
//! on up to NOTICE_LINES lines so what to do is never cut away.

use nonos_app_skeleton::PaintBuffer;

use super::bubble::width;
use alloc::string::String;
use alloc::vec::Vec;

use super::fit::{ellipsize, wrap};
use super::metrics::{small_px, title_px, Metrics, HEADER_H, PAD, SMALL_LINE};
use super::view::{Span, View};

pub fn header(fb: &mut PaintBuffer, v: &View, s: Span) {
    let (m, c, model) = (v.m, &v.c, v.model);
    let pad = m.px(PAD);
    let bottom = m.px(HEADER_H);
    fb.fill_rect(s.x, 0, s.w, bottom, c.ground);
    fb.fill_rect(s.x, bottom - 1, s.w, 1, c.rule);
    let carrier = crate::model::says::link_words(model.conn);
    let cw = width(carrier, small_px());
    let mut right = (s.x + s.w).saturating_sub(pad + cw);
    fb.text_ttf(right as i32, m.px(20) as i32, carrier, c.muted, small_px());
    if let Some(word) = crate::model::home::word(&model.home) {
        let (ww, gap) = (width(word, small_px()) + 2 * m.px(6), m.px(10));
        right = right.saturating_sub(ww + gap);
        fb.fill_rect(right, m.px(16), ww, m.px(20), c.selected);
        fb.text_ttf((right + m.px(6)) as i32, m.px(20) as i32, word, c.text, small_px());
    }
    let name = model.current().map_or("SimpleX", |chat| chat.name.as_str());
    let name = ellipsize(name, title_px(), right.saturating_sub(s.x + 2 * pad));
    fb.text_ttf((s.x + pad) as i32, m.px(15) as i32, &name, c.text, title_px());
    let room = s.w.saturating_sub(2 * pad);
    let lines = notice_lines(&model.notice, room);
    let said = lines.iter().flat_map(|l| l.split_whitespace());
    crate::model::asking::drawn(said.eq(model.notice.split_whitespace()));
    fb.fill_rect(s.x, bottom, s.w, notice_band(m, lines.len()), c.ground);
    let ink = if model.route_down { c.fail } else { c.muted };
    for (i, line) in lines.iter().enumerate() {
        let y = bottom + m.px(6) + i as u32 * m.px(SMALL_LINE);
        fb.text_ttf((s.x + pad) as i32, y as i32, line, ink, small_px());
    }
}

/// The most lines the notice takes under the header.
pub const NOTICE_LINES: usize = 3;

/// The notice wrapped to `w`, on at most NOTICE_LINES lines, the last cut
/// with an ellipsis when it goes on.
pub fn notice_lines(notice: &str, w: u32) -> Vec<String> {
    if notice.is_empty() {
        return Vec::new();
    }
    let mut lines = wrap(notice, small_px(), w);
    if lines.len() > NOTICE_LINES {
        let rest = lines.split_off(NOTICE_LINES - 1).join(" ");
        lines.push(ellipsize(&rest, small_px(), w));
    }
    lines
}

/// The height under the header the notice's `lines` take: one line's band
/// with none or one, and a line more for each after.
pub fn notice_band(m: Metrics, lines: usize) -> u32 {
    m.px(28) + lines.saturating_sub(1) as u32 * m.px(SMALL_LINE)
}
