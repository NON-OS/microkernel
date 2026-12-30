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
use super::fit::{ellipsize, wrap};
use super::hit::{
    compose_at, way_chip, way_room, ways_at, ways_card, ways_words, ways_words_at, WAYS_WORDS_H,
};
use super::metrics::{body_px, small_px, title_px, GAP, HEADER_H, PAD, SMALL_LINE};
use super::paint_field::{field, Field};
use super::paint_header::header;
use super::sheet::card;
use super::view::{Span, View};
use crate::model::begin::{COMMAND_HINT, WAYS};
use crate::model::chat::Chat;
use crate::model::focus::Focus;
use crate::model::says::{CHAT_START, FETCHING_OLDER, NEWER_BELOW};

const HINT: &str = "message";
/// The hint of a chat with disappearing messages: on this side its time
/// counts from sending, on theirs from reading (docs/using/simplex.md).
pub const HINT_TIMED: &str = "message that disappears after its set time";

fn items(fb: &mut PaintBuffer, v: &View, s: Span, top: u32, bottom: u32) {
    let m = v.m;
    let Some(chat) = v.model.current() else { return };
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
        fb.text_ttf(x, (y - line) as i32, edge, v.c.muted, small_px());
    }
    if chat.below > 0 {
        let bar = bottom.saturating_sub(line + m.px(GAP) / 2);
        fb.fill_rect(s.x, bar, s.w, bottom - bar, v.c.pane);
        fb.text_ttf(x, bottom.saturating_sub(line) as i32, NEWER_BELOW, v.c.muted, small_px());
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

/// The ways to begin, one pressable row each on a card, under the words
/// that say why, where the open chat would be.
fn ways(fb: &mut PaintBuffer, v: &View, s: Span, h: u32) {
    let (m, c) = (v.m, &v.c);
    let words = ways_words(m, s.w, crate::model::says::nothing_open(v.model));
    card(fb, m, c, ways_card(m, s.x, s.w, h, words.len()));
    let (x, mut y) = ways_words_at(m, s.x, s.w, h, words.len());
    let rows = ways_at(m, s.x, s.w, h, words.len());
    for line in &words {
        fb.text_ttf(x as i32, y as i32, line, c.text, title_px());
        y += m.px(WAYS_WORDS_H);
    }
    for (&(x, y, w, h), way) in rows.iter().zip(WAYS.iter()) {
        let r = m.px(10).min(h / 2);
        fb.fill_round(x, y, w, h, r, c.ground);
        fb.stroke_round(x, y, w, h, r, 1, c.rule);
        fb.fill_rect(
            x + m.px(PAD),
            y + m.px(14),
            m.px(3),
            h.saturating_sub(2 * m.px(14)),
            c.accent,
        );
        let (chip_w, chip_h) = way_chip(m, way.keys);
        let room = way_room(m, w, way.keys);
        // Two lines when one is too narrow, as at the largest text in half a
        // screen; the row is tall enough for both at every size.
        let mut lines = wrap(way.says, body_px(), room);
        if lines.len() > 2 {
            let rest = lines[1..].join(" ");
            lines.truncate(1);
            lines.push(ellipsize(&rest, body_px(), room));
        }
        let line = m.px(SMALL_LINE) + m.px(4);
        let block = line * lines.len() as u32;
        let mut text_y = (y + h / 2).saturating_sub(block / 2) as i32;
        for says in &lines {
            fb.text_ttf((x + 2 * m.px(PAD)) as i32, text_y, says, c.text, body_px());
            text_y += line as i32;
        }
        let chip_x = (x + w).saturating_sub(m.px(PAD) + chip_w);
        let chip_y = y + (h - chip_h.min(h)) / 2;
        fb.stroke_round(chip_x, chip_y, chip_w, chip_h, chip_h / 2, 1, c.rule);
        let keys_y = (chip_y + chip_h / 2).saturating_sub(m.px(8)) as i32;
        fb.text_ttf((chip_x + m.px(8)) as i32, keys_y, way.keys, c.muted, small_px());
    }
}

/// The right pane with a chat; with no chat open, the ways to begin one and
/// no message field.
pub fn chat(fb: &mut PaintBuffer, v: &View, s: Span, h: u32) {
    let m = v.m;
    fb.fill_rect(s.x, 0, s.w, h, v.c.ground);
    if v.model.begins() {
        header(fb, v, s);
        ways(fb, v, s, h);
        return;
    }
    let (fx, compose_y, fw, fh) = compose_at(m, s.x, s.w, h);
    let floor = compose_y.saturating_sub(m.px(GAP));
    let notice =
        super::paint_header::notice_lines(&v.model.notice, s.w.saturating_sub(2 * m.px(PAD)));
    let band = super::paint_header::notice_band(m, notice.len());
    items(fb, v, s, m.px(HEADER_H) + band, floor);
    header(fb, v, s);
    fb.fill_rect(s.x, floor, s.w, h - floor, v.c.ground);
    let focused = v.model.focus == Focus::Compose;
    let f = Field { x: fx, y: compose_y, w: fw, h: fh, focused };
    let hint = match v.model.current() {
        None => COMMAND_HINT,
        Some(c) if c.timer.is_some() => HINT_TIMED,
        Some(_) => HINT,
    };
    field(fb, &f, &v.model.compose, hint, m, &v.c);
}
