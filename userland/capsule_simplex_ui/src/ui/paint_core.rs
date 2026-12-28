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
//! The core before it is up (model/screen.rs): installing, starting, or
//! stopped with why and the key that starts it again.

use nonos_app_skeleton::PaintBuffer;

use super::fit::wrap;
use super::metrics::{BODY_PX, HEADER_H, LINE, PAD, SMALL_PX, TITLE_PX};
use super::view::{Span, View};
use crate::model::says::TRY_AGAIN;
use crate::model::screen::Screen;
use crate::model::start_again::again_words as again_in;

/// The try-again button.
const BUTTON_W: u32 = 220;
const BUTTON_H: u32 = 34;

fn words(screen: Screen) -> (&'static str, &'static str, &'static str) {
    match screen {
        Screen::Installing => (
            "Installing the SimpleX core",
            "It comes from the Marketplace over the anonymity network. This can take minutes.",
            "",
        ),
        Screen::Starting => (
            "Starting SimpleX",
            "The first start makes its databases, which can take minutes on a slow machine.",
            "",
        ),
        Screen::Stopped(_) => ("SimpleX stopped", "", TRY_AGAIN),
        Screen::Chats => ("", "", ""),
    }
}

pub fn core(fb: &mut PaintBuffer, v: &View, s: Span, h: u32) {
    let (m, c) = (v.m, &v.c);
    let (x, mut y) = (s.x + m.px(PAD) * 2, m.px(HEADER_H));
    let w = s.w.saturating_sub(4 * m.px(PAD));
    fb.fill_rect(s.x, 0, s.w, h, c.ground);
    let (title, note, key) = words(v.screen);
    fb.text_ttf(x as i32, y as i32, title, c.text, TITLE_PX);
    y += m.px(34);
    let why = match v.screen {
        Screen::Stopped(why) => why,
        _ => note,
    };
    for line in wrap(why, BODY_PX, w) {
        fb.text_ttf(x as i32, y as i32, &line, c.muted, BODY_PX);
        y += m.px(LINE);
    }
    if let Some(s) = v.again_s.filter(|_| matches!(v.screen, Screen::Stopped(_))) {
        y += m.px(6);
        fb.text_ttf(x as i32, y as i32, &again_in(s), c.muted, SMALL_PX);
        y += m.px(LINE);
    }
    if !key.is_empty() {
        y += m.px(10);
        let bw = m.px(BUTTON_W).min(w);
        fb.fill_rect(x, y, bw, m.px(BUTTON_H), c.accent);
        fb.text_ttf((x + m.px(PAD)) as i32, (y + m.px(9)) as i32, key, c.on_accent, BODY_PX);
    }
}
