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

//! Menu: the label of a danger row reads as body text at 4.5:1 on the panel, on
//! the hover wash and on a pressed and held row, in every scheme and high
//! contrast, read back from the pixels drawn. A disabled danger row, and a
//! danger row in a disabled menu, need only be drawn visibly.

use nonos_toolkit::widgets::{Item, Menu, State};

use super::hide::Hide;
use super::legible::{assert_legible_in, Off, Read, NONE};
use super::serial::serial;
use crate::wcag::BODY;

const LABEL: &str = "Löschen — 削除";
const OFF: &str = "Leeren";

/// A danger item with keys, and a disabled one.
static ITEMS: [Item; 2] =
    [Item::new(LABEL).shortcut("Entf").danger(), Item::new(OFF).danger().disabled()];

/// Every ink to read: the live danger label plain, hovered, pressed and
/// held, then the disabled one.
fn reads() -> Vec<Read<Menu<'static>>> {
    let m = Menu::new(&ITEMS);
    let (h, p) = (m.hovered(Some(0)), m.pressed(Some(0)));
    let lit = [("plain", m), ("hovered", h), ("pressed", p), ("held", h.pressed(Some(0)))];
    let read = |what, on, run, floor| Read { what, on, off: Off::Hide(Hide::Text(run)), floor };
    let mut all: Vec<_> = lit.into_iter().map(|(what, on)| read(what, on, LABEL, BODY)).collect();
    all.push(read("disabled", m, OFF, NONE));
    all
}

#[test]
fn menu_danger_labels_read_on_the_panel_and_every_lit_row() {
    let _g = serial();
    let off = State { disabled: true, ..State::default() };
    assert_legible_in(&reads(), || [State::default(), off].into_iter());
}
