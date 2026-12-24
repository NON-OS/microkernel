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
//! the whole window until any key closes it, or, when the chosen text size
//! makes it taller than the window, over pages that Space turns. Drawn in the
//! toolkit type at the sizes of the rest of Files, so it scales with the
//! display and the text size.

extern crate alloc;

use nonos_app_skeleton::{EventOutcome, InputEvent, PaintBuffer};
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

use super::help_pages::{help_layout, KEYS};
use super::state::{Mode, State};

/// The key help over the whole window, in the type of the rest of Files:
/// the keys in two columns, each key beside what it does, on the page the
/// person turned to. A help of more than one page says which this is and
/// that Space turns it.
pub fn paint_help(state: &State, fb: &mut PaintBuffer) {
    let r = roles();
    fb.clear(r.bg.argb());
    let l = help_layout(fb.width, fb.height);
    let at = state.help_page.min(l.pages.len() - 1);
    text::left(fb, l.left, l.title_y as i32, "Keyboard shortcuts", r.text, l.title_px);
    for p in &l.pages[at] {
        let (key, does) = KEYS[p.key];
        text::left(fb, p.x, p.y as i32, key, r.accent, l.body_px);
        for (n, (s, e)) in p.lines.iter().enumerate() {
            let y = (p.y + n as u32 * l.line) as i32;
            // Wrapped to the room, so only a word wider than it is cut.
            let shown = text::truncate(&does[*s..*e], l.room, l.body_px);
            text::left(fb, p.x + l.key_w, y, &shown, r.muted, l.body_px);
        }
    }
    let foot = match l.pages.len() {
        1 => alloc::string::String::from("Press any key to close"),
        n => alloc::format!("Page {} of {n}: Space turns the page, any other key closes", at + 1),
    };
    text::left(fb, l.left, l.foot_y as i32, &foot, r.quiet, l.body_px);
}

/// Space turns a help of more than one page, round to the first after the
/// last; any other key dismisses the help back to browsing.
pub fn on_key(state: &mut State, event: InputEvent) -> EventOutcome {
    let pages = help_layout(state.win_w, state.win_h).pages.len();
    if event.code == b' ' as u32 && pages > 1 {
        state.help_page = (state.help_page + 1) % pages;
        return EventOutcome::Repaint;
    }
    state.mode = Mode::Browse;
    state.status = b"click or Enter to open";
    EventOutcome::Repaint
}
