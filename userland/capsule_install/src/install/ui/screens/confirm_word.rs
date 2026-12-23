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

//! The word: what to type and what it starts, and the text as typed. Once
//! it matches, the line says what Enter does now, in amber when that
//! destroys something.

use alloc::format;

use nonos_blk_client::Disk;
use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::field;
use nonos_brand::screen::ink::Style;
use nonos_brand::screen::layout::Layout;
use nonos_brand::screen::lines::flow;
use nonos_brand::screen::theme::{FG, REFUSED};

use crate::install::state::State;

/// Enter starts it: there is something to start and its word is typed.
pub fn word_right(state: &State) -> bool {
    let word = state.selected_disk().map(Disk::confirm_word);
    state.ready() && word.is_some_and(|w| state.typed == w.as_bytes())
}

/// One line and the bar under it.
pub fn height(l: &Layout) -> u32 {
    Style::Strong.step(l) + l.pad / 2 + field::height(l)
}

pub fn word(state: &State, d: &Disk, cv: &mut Canvas, y: u32) {
    let l = cv.l;
    let does = if state.removing() {
        "remove NØNOS from this disk"
    } else if state.updating() {
        "update NØNOS and keep your data"
    } else {
        "erase this disk and install NØNOS"
    };
    let word = d.confirm_word();
    let (line, colour) = if !word_right(state) {
        (format!("Type \"{word}\" to {does}."), FG)
    } else if state.updating() {
        (format!("Enter will {does}."), FG)
    } else {
        (format!("Enter will {does}."), REFUSED)
    };
    let y = flow(cv, (l.col_x, y), l.col_w, &line, Style::Strong, colour);
    field::draw(cv, y + l.pad / 2, &state.typed, "");
}
