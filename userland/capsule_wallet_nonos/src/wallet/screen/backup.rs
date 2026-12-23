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
//! The recovery words, on screen until the person says they are written
//! down. All of them at once at every Text size: a person who sees half the
//! words writes half of them. The words are the wallet, and there is no way
//! back from here but to say so.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::hits::{self, Press};
use crate::wallet::look::ink::{AMBER, BORDER, DIM, GROUND, SOFT, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, text, width, wrapped};
use crate::wallet::look::shapes::{button, button_h, frame, Style};
use crate::wallet::state::State;

const TITLE: &str = "Write these words on paper";
const LEAD: &str = "In this order, all of them. Whoever holds them holds the wallet: never type \
    them into a website and never photograph them.";
const COLS: u32 = 4;

pub fn backup(state: &State, fb: &mut PaintBuffer) {
    hits::clear();
    fb.clear(GROUND);
    let left = px(72);
    let w = fb.width.saturating_sub(2 * left);
    let mut y = px(40);
    plain(fb, left, y, Kind::Title, TITLE);
    y += line(Kind::Title) + px(8);
    y += wrapped(fb, left, y, w, Kind::Body, LEAD, SOFT) + px(16);
    y += grid(state, fb, Rect::new(left, y, w, 0)) + px(14);
    /* Where this wallet is kept, or that it is not: here, where the words
     * are the only way back. After the first press, what it does. */
    let kept = state.vault.kept_note.map(super::status_words::capital);
    if let Some(note) = state.failure.or(kept.as_deref()) {
        wrapped(fb, left, y, w, Kind::Body, note, AMBER);
    }
    let row = fb.height.saturating_sub(px(40) + button_h());
    let label = if state.keys.armed { "All are on paper" } else { "I wrote them down" };
    hits::put(Press::Footer(0), button(fb, left, row, label, Style::Primary));
}

/// The words, numbered, read left to right; the height used.
fn grid(state: &State, fb: &mut PaintBuffer, at: Rect) -> u32 {
    let count = state.custody.backup_count as usize;
    let gap = px(8);
    let cell = Rect::new(0, 0, (at.w - (COLS - 1) * gap) / COLS, line(Kind::Field) + px(12));
    for (i, &index) in state.custody.backup_words.iter().take(count).enumerate() {
        let (col, row) = (i as u32 % COLS, i as u32 / COLS);
        let (x, y) = (at.x + col * (cell.w + gap), at.y + row * (cell.h + gap));
        frame(fb, Rect::new(x, y, cell.w, cell.h), 1, BORDER);
        let n = alloc::format!("{}", i + 1);
        let words = x + px(14) + width(Kind::Field, "24") + px(12);
        text(fb, x + px(14), y + px(6), Kind::Field, &n, DIM);
        let word = nonos_hd::ENGLISH_WORDLIST.get(index as usize).copied().unwrap_or("");
        text(fb, words, y + px(6), Kind::Field, word, TEXT);
    }
    let rows = (count as u32).div_ceil(COLS);
    rows * (cell.h + gap)
}
