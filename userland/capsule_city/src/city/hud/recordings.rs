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

pub const WIDTH: u32 = 360;
const ROW: u32 = 22;
const SHOWN: usize = 12;

/// The first eight hex digits of the file name of a recording, its log id.
fn short(name: &str) -> &str {
    name.get(..8).unwrap_or(name)
}

pub fn list(fb: &mut PaintBuffer, names: &[alloc::string::String], picked: usize) {
    let first = picked.saturating_sub(SHOWN - 1);
    let shown = names.len().saturating_sub(first).min(SHOWN);
    let h = PAD * 2 + 44 + ROW * shown.max(1) as u32;
    let x = (fb.width.saturating_sub(WIDTH)) / 2;
    let y = (fb.height.saturating_sub(h)) / 2;
    glass(fb, x, y, WIDTH, h);
    fb.text_ttf((x + PAD) as i32, (y + PAD) as i32, "Recordings", INK, BODY);
    fb.text_ttf(
        (x + PAD) as i32,
        (y + PAD + 18) as i32,
        "Up, Down to pick  Enter replay  R close",
        MUTED,
        SMALL,
    );
    if names.is_empty() {
        fb.text_ttf(
            (x + PAD) as i32,
            (y + PAD + 44) as i32,
            "Nothing kept yet: logs are saved every half minute",
            MUTED,
            SMALL,
        );
        return;
    }
    for (i, name) in names.iter().enumerate().skip(first).take(shown) {
        let ry = y + PAD + 44 + (i - first) as u32 * ROW;
        if i == picked {
            fb.fill_round(x + 6, ry - 3, WIDTH - 12, ROW - 2, 6, 0x404F_D8E8);
        }
        let label = alloc::format!("log {}", short(name));
        fb.text_ttf((x + PAD) as i32, ry as i32, &label, INK, SMALL);
    }
}

pub fn banner(fb: &mut PaintBuffer, name: &str) {
    let text = alloc::format!("Replaying log {}   Esc returns to the live city", short(name));
    let w = fb.measure_ttf(&text, SMALL).max(0) as u32 + PAD * 2;
    let x = (fb.width.saturating_sub(w)) / 2;
    fb.fill_round(x, MARGIN, w, 30, 15, 0xE0FF_C46A);
    fb.text_ttf((x + PAD) as i32, (MARGIN + 8) as i32, &text, 0xFF14_1008, SMALL);
}
