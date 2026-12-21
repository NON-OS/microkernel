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

//! The floating panels the menu bar opens: a card over the shell whose row
//! index doubles as the action selector.

use alloc::vec::Vec;
use nonos_app_skeleton::{KEY_DOWN, KEY_ENTER, KEY_UP};

use super::specials::SPECIALS;

#[derive(Clone, Copy, PartialEq)]
pub(in crate::editor) enum Panel {
    WordCount,
    Special,
}

pub(in crate::editor) fn panel_title(panel: Panel) -> &'static str {
    match panel {
        Panel::WordCount => "Word Count",
        Panel::Special => "Special Character",
    }
}

pub(in crate::editor) fn panel_note(panel: Panel) -> Option<&'static str> {
    match panel {
        Panel::WordCount => Some("Click anywhere to close"),
        Panel::Special => None,
    }
}

pub(in crate::editor) fn special_labels() -> Vec<&'static str> {
    SPECIALS.iter().map(|(label, _)| *label).collect()
}

/// What a key does to an open panel.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::editor) enum PanelKey {
    /// The panel stays open with this row held.
    Hold(Option<usize>),
    /// The panel closes and this row is picked.
    Pick(usize),
    /// The panel closes.
    Close,
}

/// What `code` does to a panel of `rows` picking rows with `held` held. Up
/// and Down move the held row, wrapping, Enter picks it, and any other key
/// closes the panel, as every key closes one that picks nothing.
pub(in crate::editor) fn panel_key(rows: usize, held: Option<usize>, code: u32) -> PanelKey {
    let held = held.filter(|&i| i < rows);
    match (code, held) {
        _ if rows == 0 => PanelKey::Close,
        (KEY_DOWN, h) => PanelKey::Hold(Some(h.map_or(0, |i| (i + 1) % rows))),
        (KEY_UP, h) => PanelKey::Hold(Some(h.map_or(rows - 1, |i| (i + rows - 1) % rows))),
        (KEY_ENTER, Some(i)) => PanelKey::Pick(i),
        (KEY_ENTER, None) => PanelKey::Hold(None),
        _ => PanelKey::Close,
    }
}
