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

//! The key help of Files: every key the window takes and what it does, over
//! the whole window until any key closes it. Drawn in the toolkit type at the
//! sizes of the rest of Files, so it scales with the display and the text size.

use nonos_app_skeleton::{EventOutcome, InputEvent, PaintBuffer};
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

use super::layout::{font, px, ROW_NAME_PX};
use super::state::{Mode, State};

/// The margin, the title size, the gap under the title and between the two
/// columns, and the space between rows, in logical pixels.
const MARGIN: u32 = 32;
const TITLE_PX: f32 = 26.0;
const UNDER_TITLE: u32 = 20;
const COLUMN_GAP: u32 = 48;
const ROW_GAP: u32 = 10;

/// Each key and what it does, in the order of the tour: moving, choosing,
/// making, changing, finding, then this help.
const KEYS: [(&str, &str); 19] = [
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

/// The key help over the whole window, in the type of the rest of Files:
/// the keys in two columns, each key beside what it does.
pub fn paint_help(fb: &mut PaintBuffer) {
    let r = roles();
    fb.clear(r.bg.argb());
    let (title, body) = (font(TITLE_PX), font(ROW_NAME_PX));
    let line = |f: f32| line_height(f).max(0) as u32;
    let (left, mut top) = (px(MARGIN), px(MARGIN));
    text::left(fb, left, top as i32, "Keyboard shortcuts", r.text, title);
    top += line(title) + px(UNDER_TITLE);
    let key_w = KEYS.iter().map(|k| text::width(k.0, body)).max().unwrap_or(0) + px(24);
    let half = KEYS.len().div_ceil(2);
    let col_w = fb.width.saturating_sub(px(MARGIN) * 2 + px(COLUMN_GAP)) / 2;
    for (i, (key, does)) in KEYS.iter().enumerate() {
        let x = left + (i / half) as u32 * (col_w + px(COLUMN_GAP));
        let y = (top + (i % half) as u32 * (line(body) + px(ROW_GAP))) as i32;
        text::left(fb, x, y, key, r.accent, body);
        let room = col_w.saturating_sub(key_w);
        text::left(fb, x + key_w, y, &text::truncate(does, room, body), r.muted, body);
    }
    let foot = fb.height.saturating_sub(px(MARGIN) + line(body));
    text::left(fb, left, foot as i32, "Press any key to close", r.quiet, body);
}

// Any key dismisses the help back to browsing.
pub fn on_key(state: &mut State, _event: InputEvent) -> EventOutcome {
    state.mode = Mode::Browse;
    state.status = b"click or Enter to open";
    EventOutcome::Repaint
}
