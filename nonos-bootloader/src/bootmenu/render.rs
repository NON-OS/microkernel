// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The menu on the display, and as lines on the serial port or the text
//! console: one model, drawn by display/tui.

use super::model::with;
use super::state::Frame;
use crate::display::scenes::{show, Scene};
use crate::display::term::lines::{any, page, Lines};
use crate::display::tui::screen::{menu, Key};
use crate::display::tui::text;

/// The keys the display names. The rest are in docs/boot/interface.md.
const KEYS: [Key<'static>; 3] =
    [(b"\x18\x19", b"Select"), (b"Enter", b"Start"), (b"K", b"Kernel setup")];

/// The menu on the display. Only what changed since the last frame is
/// written, so a tick of the countdown costs its digits.
pub(super) fn render(f: &Frame<'_>) {
    with(f, |m| {
        show(Scene::Menu, |c, s| menu::draw(c, s, m, &KEYS));
    });
}

/// The menu as lines.
pub(super) fn write(f: &Frame<'_>) {
    if any() {
        page();
        with(f, |m| text::menu(&mut Lines, m));
    }
}
