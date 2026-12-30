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
//! The right pane while the core's first start waits for the person's
//! name: what it is for, and its field, empty until typed.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;

use super::fit::wrap;
use super::metrics::{body_px, headline_px, small_px, COMPOSE_H, HEADLINE_LINE, LINE, SMALL_LINE};
use super::paint_field::{field, Field};
use super::sheet::{card, card_at, inside, CARD_PAD};
use super::view::{Span, View};
use crate::model::focus::Focus;
use crate::model::says::HOME_LIVE;

const ABOUT: &str = "Your contacts see this name. Enter starts SimpleX with it.";

/// The lines of the card, wrapped to `w`: what it is for, the notice when
/// there is one, and what a live session keeps.
fn lines(notice: &str, w: u32) -> (Vec<String>, Vec<String>, Vec<String>) {
    let notice = if notice.is_empty() { Vec::new() } else { wrap(notice, small_px(), w) };
    (wrap(ABOUT, body_px(), w), notice, wrap(HOME_LIVE, small_px(), w))
}

pub fn name(fb: &mut PaintBuffer, v: &View, s: Span, h: u32) {
    let (m, c, model) = (v.m, &v.c, v.model);
    fb.fill_rect(s.x, 0, s.w, h, c.ground);
    let probe = card_at(m, s.x, s.w, h, 0);
    let w = probe.2.saturating_sub(2 * m.px(CARD_PAD));
    let (about, notice, live) = lines(model.notice.as_str(), w);
    let gap = m.px(18);
    let mut inner = m.px(HEADLINE_LINE) + about.len() as u32 * m.px(LINE) + gap + m.px(COMPOSE_H);
    if !notice.is_empty() {
        inner += m.px(10) + notice.len() as u32 * m.px(SMALL_LINE);
    }
    inner += 2 * gap + live.len() as u32 * m.px(SMALL_LINE);
    let at = card_at(m, s.x, s.w, h, inner);
    card(fb, m, c, at);
    let (x, mut y, w) = inside(m, at);
    fb.text_ttf(x as i32, y as i32, "Your name in SimpleX", c.text, headline_px());
    y += m.px(HEADLINE_LINE);
    for line in &about {
        fb.text_ttf(x as i32, y as i32, line, c.muted, body_px());
        y += m.px(LINE);
    }
    y += gap;
    let focused = model.focus == Focus::Name;
    field(fb, &Field { x, y, w, h: m.px(COMPOSE_H), focused }, &model.name, "name", m, c);
    y += m.px(COMPOSE_H);
    if !notice.is_empty() {
        y += m.px(10);
        for line in &notice {
            fb.text_ttf(x as i32, y as i32, line, c.text, small_px());
            y += m.px(SMALL_LINE);
        }
    }
    y += gap;
    fb.fill_rect(x, y, w, 1, c.rule);
    y += gap;
    for line in &live {
        fb.text_ttf(x as i32, y as i32, line, c.muted, small_px());
        y += m.px(SMALL_LINE);
    }
}
