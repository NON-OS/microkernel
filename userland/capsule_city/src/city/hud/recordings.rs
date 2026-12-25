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
//! The recordings kept on disk, newest last, the picked one framed; and,
//! while one is being replayed, the banner saying which and how to leave.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;

use super::style::*;

const WIDTH: u32 = 360;
const ROW: u32 = 22;
const SHOWN: usize = 12;

/// What the list says before any log is kept.
pub const EMPTY: &str = "Nothing kept yet: logs are saved every half minute";

/// The width of the panel at the scale of the display.
pub fn width() -> u32 {
    px(WIDTH)
}

/// The first eight hex digits of the file name of a recording, its log id.
fn short(name: &str) -> &str {
    name.get(..8).unwrap_or(name)
}

/// The foot of the room the list has: over the keys at the window's foot.
pub fn floor(window_w: u32, window_h: u32) -> u32 {
    window_h.saturating_sub(margin() + px(super::keys::band(window_w)))
}

/// How many recordings the list shows at a time: twelve, or fewer where the
/// text is so large the window has not the room over its keys.
pub fn rows(window_w: u32, window_h: u32) -> usize {
    let room = floor(window_w, window_h).saturating_sub(margin() + 2 * pad() + px(44));
    ((room / px(ROW)) as usize).clamp(1, SHOWN)
}

/// The top of the list `h` tall: centred in the window, or risen to stand
/// over the keys where the text is large.
pub fn top(window_w: u32, window_h: u32, h: u32) -> u32 {
    let centred = window_h.saturating_sub(h) / 2;
    centred.min(floor(window_w, window_h).saturating_sub(h)).max(margin())
}

/// The first recording the list shows: from the top, until the picked one
/// would fall below it.
pub fn first(picked: usize, rows: usize) -> usize {
    (picked + 1).saturating_sub(rows)
}

/// The keys over the list; where it shows only some recordings, it says
/// which.
pub fn keys(names: usize, rows: usize, first: usize) -> String {
    if names <= rows {
        return String::from("Up, Down to pick  Enter replay  R close");
    }
    let last = (first + rows).min(names);
    format!("Up, Down to pick: {} to {last} of {names}  Enter replay  R close", first + 1)
}

/// The height of the list showing `shown` recordings.
pub fn height(shown: usize) -> u32 {
    pad() * 2 + px(44 + ROW * shown.max(1) as u32)
}

pub fn list(fb: &mut PaintBuffer, names: &[String], picked: usize) {
    let rows = rows(fb.width, fb.height);
    let first = first(picked, rows);
    let shown = names.len().saturating_sub(first).min(rows);
    let h = height(shown);
    let x = (fb.width.saturating_sub(width())) / 2;
    let y = top(fb.width, fb.height, h);
    glass(fb, x, y, width(), h);
    fb.text_ttf((x + pad()) as i32, (y + pad()) as i32, "Recordings", ink(), body());
    let keys = keys(names.len(), rows, first);
    fb.text_ttf((x + pad()) as i32, (y + pad() + px(18)) as i32, &keys, muted(), small());
    if names.is_empty() {
        fb.text_ttf((x + pad()) as i32, (y + pad() + px(44)) as i32, EMPTY, muted(), small());
        return;
    }
    for (i, name) in names.iter().enumerate().skip(first).take(shown) {
        let ry = y + pad() + px(44 + (i - first) as u32 * ROW);
        if i == picked {
            fb.fill_round(x + px(6), ry - px(3), width() - px(12), px(ROW - 2), px(6), select());
        }
        let label = alloc::format!("log {}", short(name));
        fb.text_ttf((x + pad()) as i32, ry as i32, &label, ink(), small());
    }
}

pub fn banner(fb: &mut PaintBuffer, name: &str) {
    banner_at(fb, name, super::layout::banner(fb, name));
}

/// The banner in the rectangle `r`.
pub fn banner_at(fb: &mut PaintBuffer, name: &str, (x, y, w, h): super::layout::Rect) {
    let around = nonos_toolkit::text::watch::panel_now();
    holds(x, y, w, h);
    fb.fill_round(x, y, w, h, h / 2, banner_fill());
    let text = super::layout::banner_text(name);
    fb.text_ttf((x + pad()) as i32, (y + px(8)) as i32, &text, on_fill(), small());
    nonos_toolkit::text::watch::panel(around);
}
