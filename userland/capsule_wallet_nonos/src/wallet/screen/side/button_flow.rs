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

//! Buttons set in rows: each on the row it fits, else on the next, so a
//! window narrower than the row of buttons, as half a screen is, keeps every
//! button whole and clickable instead of cutting the last at the edge.

use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;

use crate::wallet::look::pen::px;
use crate::wallet::look::shapes::{button, button_h, button_w, Style};
use crate::wallet::screen::hits::{self, Press};

/// The space between two buttons, and between two rows of them.
pub fn gap() -> u32 {
    px(12)
}

/// From one row of buttons to the next.
pub fn step() -> u32 {
    button_h() + gap()
}

/// The row and left edge of each of `labels`, set from `x` in rows `w` wide.
/// A button wider than a row has one to itself.
pub fn flow(labels: &[&str], x: u32, w: u32) -> Vec<(u32, u32)> {
    let (mut row, mut at, mut out) = (0, x, Vec::with_capacity(labels.len()));
    for label in labels {
        let bw = button_w(label);
        if at > x && at + bw > x + w {
            (row, at) = (row + 1, x);
        }
        out.push((row, at));
        at += bw + gap();
    }
    out
}

/// How many rows `labels` take, `w` wide.
pub fn rows(labels: &[&str], w: u32) -> u32 {
    flow(labels, 0, w).last().map_or(1, |(row, _)| row + 1)
}

/// The buttons from `x`, `y` in rows `w` wide, each press taken unless it
/// is off; the top of the last row and the right end of the widest row.
pub fn buttons(
    fb: &mut PaintBuffer,
    (x, y, w): (u32, u32, u32),
    items: &[(&str, Style, Press)],
) -> (u32, u32) {
    let labels: Vec<&str> = items.iter().map(|(l, _, _)| *l).collect();
    let mut last = (y, x);
    for ((label, style, press), (row, bx)) in items.iter().zip(flow(&labels, x, w)) {
        let r = button(fb, bx, y + row * step(), label, *style);
        if *style != Style::Off {
            hits::put(*press, r);
        }
        last = (r.y, last.1.max(r.x + r.w));
    }
    last
}
