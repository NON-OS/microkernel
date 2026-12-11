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

//! The list a select opens: its options, drawn by the browser over the
//! page as a shared Menu (ui::select_menu), chosen with the pointer or with Up, Down,
//! Home, End, Enter and Esc.
//!
//! The list lets the reader choose any option, so a search filter, a
//! country or a sort order need not stay where the page put it. What it
//! holds and where it goes are decided here, apart from the window, so they
//! are proved on the host.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_toolkit::widgets::Pointer;

mod moves;
mod open;

/// One row: an option, or the heading of an optgroup, which is not chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The node of the option, or of the optgroup for a heading.
    pub id: usize,
    pub label: String,
    /// Disabled, or itself in a disabled optgroup.
    pub disabled: bool,
    pub heading: bool,
    /// Selected when the list opened, or chosen since.
    pub selected: bool,
}

impl Row {
    /// Whether the reader can choose it: an option, not disabled.
    pub fn choosable(&self) -> bool {
        !self.disabled && !self.heading
    }
}

/// Rows shown at once; more scroll within the list.
pub const MAX_ROWS: usize = 12;

/// An open list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectList {
    /// The select it belongs to.
    pub select: usize,
    pub rows: Vec<Row>,
    /// The highlighted row, which Enter chooses.
    pub hi: usize,
    /// The first row shown.
    pub first: usize,
    /// A `multiple` select: a choice toggles and the list stays open.
    pub multiple: bool,
    /// The width of the list in drawing pixels: its widest row or its select,
    /// if wider, measured once by the window when the list opens (0 until
    /// then), so it keeps its width while it scrolls.
    pub widest: u32,
    /// How many rows the placed list holds, at most `MAX_ROWS`, set by the
    /// window when the list opens.
    pub fits: usize,
    /// The pointer over the list, which lights the row a press holds.
    pub pointer: Pointer,
}
