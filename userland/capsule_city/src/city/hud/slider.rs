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
//! Paint the tape range, playhead, playback speed and current state.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::{Bounds, Playhead, SPEEDS};

use super::style::*;

/// The height of the slider, logical.
const HEIGHT: u32 = 54;

/// The height of the slider at the scale of the display.
pub fn height() -> u32 {
    px(HEIGHT)
}

/// "2:05" for 125 seconds, "1:02:05" past an hour.
pub fn clock(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// Draw the time slider for a live tape or a saved recording.
pub fn paint(fb: &mut PaintBuffer, playhead: Playhead, b: Bounds, label: &str, replaying: bool) {
    let (x, w) = (margin(), fb.width.saturating_sub(2 * margin()));
    let h = height();
    let y = fb.height.saturating_sub(margin() + h + px(super::keys::band(fb.width)));
    glass(fb, x, y, w, h);
    let at = playhead.moment(b);
    let (state, colour) = match playhead {
        Playhead::Live if replaying => (String::from("END"), WARM),
        Playhead::Live => (String::from("LIVE"), EMBER),
        Playhead::Held { .. } => (format!("-{}", clock(b.end - at)), WARM),
        Playhead::Playing { speed, .. } => {
            (format!("-{}  x{}", clock(b.end - at), SPEEDS[speed]), SEALED)
        }
    };
    chip_filled(fb, x + pad(), y + px(15), &state, colour);
    let track_x = x + pad() + px(120);
    let track_w = w.saturating_sub(pad() * 2 + px(120 + 170));
    let mid = y + h / 2;
    let (bar, round) = (px(4), px(2));
    fb.fill_round(track_x, mid - round, track_w, bar, round, TRACK);
    let span = b.end.saturating_sub(b.first).max(1);
    let filled = ((at - b.first.min(at)) as u128 * track_w as u128 / span as u128) as u32;
    fb.fill_round(track_x, mid - round, filled.max(bar), bar, round, ACCENT);
    let knob = px(7);
    fb.fill_round(track_x + filled.saturating_sub(knob), mid - knob, 2 * knob, 2 * knob, knob, INK);
    let keys = "Left Right  Space  [ ]  End  F fork";
    let tx = (track_x + track_w + px(16)) as i32;
    fb.text_ttf(tx, (y + px(10)) as i32, label, INK, small());
    fb.text_ttf(tx, (y + px(28)) as i32, keys, MUTED, small());
}
