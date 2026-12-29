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

//! The right pane: the open chat's items, newest at the bottom, above the
//! compose line and under the header.

use nonos_app_skeleton::PaintBuffer;

use super::bubble::layout;
use super::bubble_draw::draw;
use super::fit::wrap;
use super::metrics::{BODY_PX, COMPOSE_H, GAP, HEADER_H, LINE, PAD, SMALL_LINE, SMALL_PX};
use super::paint_field::{field, Field};
use super::paint_header::header;
use super::view::{Span, View};
use crate::model::chat::Chat;
use crate::model::focus::Focus;
use crate::model::says::{CHAT_START, FETCHING_OLDER, NEWER_BELOW};

const HINT: &str = "message";
const HINT_TIMED: &str = "message, which disappears after it is read";

fn items(fb: &mut PaintBuffer, v: &View, s: Span, top: u32, bottom: u32) {
    let m = v.m;
    let Some(chat) = v.model.current() else {
        let (x, max) = (s.x + m.px(PAD), s.w.saturating_sub(2 * m.px(PAD)).min(m.px(560)));
        let words = crate::model::says::nothing_open(v.model);
        for (n, line) in wrap(words, BODY_PX, max).iter().enumerate() {
            let y = top + m.px(PAD) + n as u32 * m.px(LINE);
            fb.text_ttf(x as i32, y as i32, line, v.c.muted, BODY_PX);
        }
        return;
    };
    let line = m.px(SMALL_LINE);
    let mut y = if chat.below > 0 { bottom.saturating_sub(line + m.px(GAP)) } else { bottom };
    let shown = chat.items.len().saturating_sub(chat.below);
    let mut reached_oldest = true;
    for item in chat.items[..shown].iter().rev() {
        let b = layout(item, s.w * 7 / 10, m);
        if y < top + b.h {
            reached_oldest = false;
            break;
        }
        y -= b.h;
        draw(fb, &b, item.preview.as_ref(), (s.x, s.w, y), m, &v.c);
        if v.model.picked == Some(item.id) {
            fb.fill_rect(s.x + m.px(3), y, m.px(3), b.h, v.c.accent);
        }
        y = y.saturating_sub(m.px(GAP));
    }
    let x = (s.x + m.px(PAD)) as i32;
    if let Some(edge) = edge(chat).filter(|_| reached_oldest && y >= top + line) {
        fb.text_ttf(x, (y - line) as i32, edge, v.c.muted, SMALL_PX);
    }
    if chat.below > 0 {
        let bar = bottom.saturating_sub(line + m.px(GAP) / 2);
        fb.fill_rect(s.x, bar, s.w, bottom - bar, v.c.pane);
        fb.text_ttf(x, bottom.saturating_sub(line) as i32, NEWER_BELOW, v.c.muted, SMALL_PX);
    }
}

/// What is said above the oldest item kept, once the view reaches it.
fn edge(chat: &Chat) -> Option<&'static str> {
    match (chat.asked, chat.older) {
        (Some(_), _) => Some(FETCHING_OLDER),
        (None, false) => Some(CHAT_START),
        (None, true) => None,
    }
}

pub fn chat(fb: &mut PaintBuffer, v: &View, s: Span, h: u32) {
    let (m, pad) = (v.m, v.m.px(PAD));
    fb.fill_rect(s.x, 0, s.w, h, v.c.ground);
    let compose_y = h.saturating_sub(pad + m.px(COMPOSE_H));
    let floor = compose_y.saturating_sub(m.px(GAP));
    items(fb, v, s, m.px(HEADER_H) + m.px(28), floor);
    header(fb, v, s);
    fb.fill_rect(s.x, floor, s.w, h - floor, v.c.ground);
    let focused = v.model.focus == Focus::Compose;
    let f = Field { x: s.x + pad, y: compose_y, w: s.w - 2 * pad, h: m.px(COMPOSE_H), focused };
    let timed = v.model.current().is_some_and(|c| c.timer.is_some());
    field(fb, &f, &v.model.compose, if timed { HINT_TIMED } else { HINT }, m, &v.c);
}
