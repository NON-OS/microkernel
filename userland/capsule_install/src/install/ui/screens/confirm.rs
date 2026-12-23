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

//! The last stop before the erase: the disk named again with what is on it
//! and what becomes of that, everything the install writes, and the word to
//! type. Enter does nothing until the word matches, and nothing at all for
//! a disk that cannot take NØNOS. On a disk an update could keep, two rows
//! choose between updating it and erasing it.

use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::rows::{Row, Rows};

use super::confirm_fate::fate;
use super::confirm_plan::plan;
use super::confirm_word::{height as word_height, word};
use crate::install::state::{Choice, State};
use crate::install::ui::disk::block;
use crate::install::ui::latin::latin;

/// Each row, and what it does to the data on the disk.
const ROWS: [(&str, &str); 2] = [
    ("Update NØNOS (keep my data)", "Keeps your data"),
    ("Erase everything and install", "Erases your data"),
];

pub fn paint(state: &State, cv: &mut Canvas) {
    let Some(d) = state.selected_disk() else { return };
    let l = cv.l;
    let mut y = block(cv, d, &fate(state, d)) + l.pad;
    if state.offers_update() {
        let said = ROWS.map(|(name, does)| (latin(name), latin(does)));
        let rows = said.each_ref().map(|(name, does)| Row { name, value: does, ..Row::default() });
        let sel = usize::from(state.choice != Choice::Update);
        y = Rows { y, row_h: l.tight_h, ..Rows::column(&l) }.draw(cv, &rows, sel) + l.pad;
    }
    y = plan(state, cv, y);
    if state.ready() {
        // The space above the word, with part of the air the last row left
        // below it, gives way before the word runs into the keys.
        let last = l.body_end.saturating_sub(word_height(&l));
        word(state, d, cv, (y + l.gap).min(last.max(y - l.pad / 2)));
    }
}
