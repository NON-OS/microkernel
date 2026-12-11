// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The review being written, under the reviews of the app: its stars, its
//! words with a caret, and what posting it means.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

use super::bytes::as_str;
use super::metrics::metrics;
use crate::store::draft::{Draft, HEADING, NOTE};

const LINE: u32 = 20;
const AFTER: u32 = 4;
/// Enough for the most words a draft holds at the narrowest pane.
const TEXT_LINES: usize = 8;
const NOTE_LINES: usize = 3;

pub fn paint(fb: &mut PaintBuffer, draft: &Draft, (left, room): (u32, u32), top: i32) -> i32 {
    let (r, m, s) = (roles(), metrics(), scale());
    let step = s.px(LINE) as i32;
    let mut top = top;
    let mut line = |fb: &mut PaintBuffer, said: &str, color, most: usize| {
        for (start, end) in text::wrap(said, room, m.small_px).into_iter().take(most) {
            text::left(fb, left, top, said.get(start..end).unwrap_or(""), color, m.small_px);
            top += step;
        }
    };
    line(fb, HEADING, r.accent, 1);
    line(fb, as_str(&draft.stars_line()), r.text, 1);
    let typed = [&draft.text[..], b"_"].concat();
    line(fb, as_str(&typed), r.text, TEXT_LINES);
    line(fb, NOTE, r.muted, NOTE_LINES);
    top + s.px(AFTER) as i32
}
