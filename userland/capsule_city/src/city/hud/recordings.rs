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

use nonos_app_skeleton::PaintBuffer;

use super::style::*;

const WIDTH: u32 = 360;
const ROW: u32 = 22;
const SHOWN: usize = 12;

/// The width of the panel at the scale of the display.
pub fn width() -> u32 {
    px(WIDTH)
}

/// The first eight hex digits of the file name of a recording, its log id.
fn short(name: &str) -> &str {
    name.get(..8).unwrap_or(name)
}

pub fn list(fb: &mut PaintBuffer, names: &[alloc::string::String], picked: usize) {
    let first = picked.saturating_sub(SHOWN - 1);
    let shown = names.len().saturating_sub(first).min(SHOWN);
    let h = pad() * 2 + px(44 + ROW * shown.max(1) as u32);
    let x = (fb.width.saturating_sub(width())) / 2;
    let y = (fb.height.saturating_sub(h)) / 2;
    glass(fb, x, y, width(), h);
    fb.text_ttf((x + pad()) as i32, (y + pad()) as i32, "Recordings", INK, body());
    fb.text_ttf(
        (x + pad()) as i32,
        (y + pad() + px(18)) as i32,
        "Up, Down to pick  Enter replay  R close",
        MUTED,
        small(),
    );
    if names.is_empty() {
        fb.text_ttf(
            (x + pad()) as i32,
            (y + pad() + px(44)) as i32,
            "Nothing kept yet: logs are saved every half minute",
            MUTED,
            small(),
        );
        return;
    }
    for (i, name) in names.iter().enumerate().skip(first).take(shown) {
        let ry = y + pad() + px(44 + (i - first) as u32 * ROW);
        if i == picked {
            fb.fill_round(x + px(6), ry - px(3), width() - px(12), px(ROW - 2), px(6), SELECT);
        }
        let label = alloc::format!("log {}", short(name));
        fb.text_ttf((x + pad()) as i32, ry as i32, &label, INK, small());
    }
}

pub fn banner(fb: &mut PaintBuffer, name: &str) {
    banner_at(fb, name, super::layout::banner(fb, name));
}

/// The banner in the rectangle `r`.
pub fn banner_at(fb: &mut PaintBuffer, name: &str, (x, y, w, h): super::layout::Rect) {
    fb.fill_round(x, y, w, h, h / 2, BANNER);
    let text = super::layout::banner_text(name);
    fb.text_ttf((x + pad()) as i32, (y + px(8)) as i32, &text, ON_FILL, small());
}
