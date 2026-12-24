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

//! Where the key help puts each key: in two columns split evenly when they
//! fit the window, as at the usual text size, and over pages filled column by
//! column when the chosen text size makes them taller than it. What a key
//! does is wrapped to its column, never cut.

extern crate alloc;

use alloc::vec::Vec;

use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::widgets::text;

use super::layout::{font, px, ROW_NAME_PX};

/// The margin, the title size, the gap under the title and between the two
/// columns, and the space between keys, in logical pixels.
const MARGIN: u32 = 32;
const TITLE_PX: f32 = 26.0;
const UNDER_TITLE: u32 = 20;
const COLUMN_GAP: u32 = 48;
const ROW_GAP: u32 = 10;

/// Each key and what it does, in the order of the tour: moving, choosing,
/// making, changing, finding, then this help.
pub const KEYS: [(&str, &str); 19] = [
    ("Arrows, j k h l", "Move and open"),
    ("Enter, l", "Open a folder or preview a file"),
    ("Backspace, h", "Up a folder"),
    ("Space", "Check or uncheck an entry"),
    ("a", "Select all in view"),
    ("n", "New file"),
    ("m", "New folder"),
    ("r", "Rename"),
    ("d", "Delete the selection or the entry under the cursor"),
    ("c, x", "Copy, cut"),
    ("p", "Paste into this folder"),
    ("o", "Duplicate"),
    ("u", "Make read-only, or writable again"),
    ("f", "Pin to or unpin from favorites"),
    ("t", "Tag or untag the selection or the entry"),
    ("s", "Sort by name, size, date or type in turn"),
    ("Wheel", "Scroll the listing"),
    ("/", "Filter: type to search"),
    ("?, Esc", "Show or hide this help"),
];

/// One key placed: which of `KEYS`, its left edge and top, and the lines
/// what it does is broken into, as byte ranges of that text.
pub struct Placed {
    pub key: usize,
    pub x: u32,
    pub y: u32,
    pub lines: Vec<(usize, usize)>,
}

/// The help laid out for a `w` by `h` window: the type sizes, where the
/// title, the descriptions and the foot go, and the keys of each page.
pub struct HelpLayout {
    pub title_px: f32,
    pub body_px: f32,
    pub line: u32,
    pub left: u32,
    pub title_y: u32,
    pub key_w: u32,
    pub room: u32,
    pub foot_y: u32,
    pub pages: Vec<Vec<Placed>>,
}

fn line_of(size: f32) -> u32 {
    line_height(size).max(0) as u32
}

/// The help for a `w` by `h` window.
pub fn help_layout(w: u32, h: u32) -> HelpLayout {
    let (title_px, body_px) = (font(TITLE_PX), font(ROW_NAME_PX));
    let line = line_of(body_px);
    let (left, gap) = (px(MARGIN), px(COLUMN_GAP));
    let top = px(MARGIN) + line_of(title_px) + px(UNDER_TITLE);
    let key_w = KEYS.iter().map(|k| text::width(k.0, body_px)).max().unwrap_or(0) + px(24);
    let col_w = w.saturating_sub(px(MARGIN) * 2 + gap) / 2;
    let room = col_w.saturating_sub(key_w);
    let foot_y = h.saturating_sub(px(MARGIN) + line);
    // The last line of a column ends a key's gap above the foot.
    let bottom = foot_y.saturating_sub(px(ROW_GAP));
    let wrapped: Vec<_> = KEYS.iter().map(|k| text::wrap(k.1, room, body_px)).collect();
    let talls: Vec<u32> = wrapped.iter().map(|w| w.len().max(1) as u32 * line).collect();
    let tall = |i: usize| talls[i];
    let advance = |i: usize| tall(i) + px(ROW_GAP);
    let col_x = |c: u32| left + c * (col_w + gap);
    let half = KEYS.len().div_ceil(2);
    let column_h = |keys: core::ops::Range<usize>| -> u32 {
        let n = keys.len();
        keys.map(advance).sum::<u32>() - if n > 0 { px(ROW_GAP) } else { 0 }
    };
    let mut pages: Vec<Vec<Placed>> = Vec::new();
    if top + column_h(0..half) <= bottom && top + column_h(half..KEYS.len()) <= bottom {
        let mut page = Vec::new();
        let mut y = [top, top];
        for (i, lines) in wrapped.into_iter().enumerate() {
            let c = (i / half) as u32;
            page.push(Placed { key: i, x: col_x(c), y: y[c as usize], lines });
            y[c as usize] += advance(i);
        }
        pages.push(page);
    } else {
        let (mut page, mut c, mut y) = (Vec::new(), 0u32, top);
        for (i, lines) in wrapped.into_iter().enumerate() {
            if y > top && y + tall(i) > bottom {
                (c, y) = (c + 1, top);
                if c == 2 {
                    pages.push(core::mem::take(&mut page));
                    c = 0;
                }
            }
            page.push(Placed { key: i, x: col_x(c), y, lines });
            y += advance(i);
        }
        pages.push(page);
    }
    HelpLayout { title_px, body_px, line, left, title_y: px(MARGIN), key_w, room, foot_y, pages }
}
