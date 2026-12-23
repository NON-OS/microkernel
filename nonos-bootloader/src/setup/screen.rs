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

//! Kernel setup on the display, and as lines on the serial port or the text
//! console: one model, drawn by display/tui. The lines say every key; the
//! display names the ones a person needs first.

extern crate alloc;

use super::flow::{Flow, Page};
use super::model::Model;
use super::review::review;
use crate::display::scenes::{show, Scene};
use crate::display::term::lines::{any, page, Lines};
use crate::display::text::Text;
use crate::display::tui::screen::{setup as art, Key};
use crate::display::tui::text::{setup, Sink};

const OPTIONS: [Key<'static>; 5] = [
    (b"\x18\x19", b"Option"),
    (b"\x11\x10", b"Change"),
    (b"Tab", b"Section"),
    (b"U", b"Undo"),
    (b"F10", b"Save and start"),
];
/// A section that is only read.
const READ: [Key<'static>; 2] = [(b"Tab", b"Section"), (b"F10", b"Save and start")];
const REVIEW: [Key<'static>; 2] = [(b"Enter", b"Save and start"), (b"Esc", b"Back")];
const KEEP: [Key<'static>; 2] = [(b"Enter", b"Keep"), (b"Esc", b"Go back")];

/// `whole`: something other than the countdown changed, so the lines are
/// written too; a second passing is not worth a page of them.
pub(super) fn draw(flow: &Flow, m: &Model, whole: bool) {
    let what: &[u8] = match flow.page {
        Page::KeepMode { .. } => b"It goes back in ",
        _ => b"Starts in ",
    };
    let left = flow.seconds().map(|s| Text::new().push(what).dec(s as u64).push(b" s"));
    let left = left.as_ref().map_or(&b""[..], Text::as_bytes);
    if whole && any() {
        page();
        lines(flow, m, left);
    }
    let changes: alloc::vec::Vec<_> = m.changes().iter().map(|c| (c.label, c.from, c.to)).collect();
    let ask = match flow.page {
        Page::Options => None,
        Page::Review => Some(art::Ask {
            title: b"Save these changes",
            text: b"They hold from this start on, until they are changed here again.",
            changes: &changes,
        }),
        Page::KeepMode { .. } => Some(art::Ask {
            title: b"Keep this resolution",
            text: b"Without an answer it goes back by itself.",
            changes: &[],
        }),
    };
    let keys: &[Key<'_>] = match flow.page {
        /* Why the saved settings were refused stands beside the countdown,
         * so it takes the room of the last two keys. */
        Page::Options if !flow.note.is_empty() && !left.is_empty() => &OPTIONS[..3],
        Page::Options if !flow.at.can_change(m) => &READ,
        Page::Options => &OPTIONS,
        Page::Review => &REVIEW,
        Page::KeepMode { .. } => &KEEP,
    };
    let gap: &[u8] = if flow.note.is_empty() || left.is_empty() { b"" } else { b"   " };
    let note = match flow.page {
        Page::Options if flow.note.is_empty() && left.is_empty() => b"Saved on this machine only",
        _ => flow.note,
    };
    let note = Text::new().push(note).push(gap);
    let view = art::View { at: flow.at, ask, keys, note: note.as_bytes(), seconds: left };
    show(Scene::Setup, |c, s| art::draw(c, s, m, &view));
}

fn lines(flow: &Flow, m: &Model, left: &[u8]) {
    let out = &mut Lines;
    match flow.page {
        Page::Options => {
            setup(out, m, &flow.at);
            out.line(b"enter change \xB7 u undo \xB7 f10 or s save and start \xB7 esc start without saving");
        }
        Page::Review => review(out, m),
        Page::KeepMode { .. } => {
            out.line(b"== kernel setup \xB7 resolution ==");
            out.line(b"Can you read this? Enter keeps the resolution, esc goes back.");
        }
    }
    for line in [left, flow.note] {
        if !line.is_empty() {
            out.line(line);
        }
    }
}
