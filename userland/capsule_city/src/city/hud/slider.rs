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
//! The time slider along the foot of the screen: the tape from its first
//! moment to the present, the playhead on it, how far back it stands, the
//! speed while it plays, and LIVE when it is at the present.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::{Bounds, Playhead, SPEEDS};

use super::style::*;

pub const HEIGHT: u32 = 54;

/// "2:05" for 125 seconds, "1:02:05" past an hour.
pub fn clock(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

pub fn paint(fb: &mut PaintBuffer, playhead: Playhead, b: Bounds, label: &str) {
    let (x, w) = (MARGIN, fb.width.saturating_sub(2 * MARGIN));
    let y = fb.height.saturating_sub(MARGIN + HEIGHT + 22);
    glass(fb, x, y, w, HEIGHT);
    let at = playhead.moment(b);
    let (state, colour) = match playhead {
        Playhead::Live => (String::from("LIVE"), EMBER),
        Playhead::Held { .. } => (format!("-{}", clock(b.end - at)), WARM),
        Playhead::Playing { speed, .. } => {
            (format!("-{}  x{}", clock(b.end - at), SPEEDS[speed]), SEALED)
        }
    };
    chip_filled(fb, x + PAD, y + 15, &state, colour);
    let track_x = x + PAD + 120;
    let track_w = w.saturating_sub(PAD * 2 + 120 + 170);
    let mid = y + HEIGHT / 2;
    fb.fill_round(track_x, mid - 2, track_w, 4, 2, 0x50A0_B8FF);
    let span = b.end.saturating_sub(b.first).max(1);
    let filled = ((at - b.first.min(at)) as u128 * track_w as u128 / span as u128) as u32;
    fb.fill_round(track_x, mid - 2, filled.max(4), 4, 2, ACCENT);
    fb.fill_round(track_x + filled.saturating_sub(7), mid - 7, 14, 14, 7, INK);
    let keys = "Left Right  Space  [ ]  End  F fork";
    fb.text_ttf((track_x + track_w + 16) as i32, (y + 10) as i32, label, INK, SMALL);
    fb.text_ttf((track_x + track_w + 16) as i32, (y + 28) as i32, keys, MUTED, SMALL);
}
