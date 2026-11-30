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

//! A key as the editor acts on it, decoded from the bytes a terminal sends.

use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    /// A printable character.
    Char(char),
    Enter,
    Tab,
    /// Shift-Tab.
    BackTab,
    Backspace,
    Delete,
    Escape,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
    /// A control chord: `b'a'..=b'z'`, or `b'@'`, `b'\\'`, `b']'`, `b'^'`,
    /// `b'_'` for the five control codes past `^Z`. Tab, Enter, Backspace and
    /// Escape arrive as their own keys.
    Ctrl(u8),
    /// Alt (or Escape then) a printable ASCII character.
    Alt(char),
    AltBackspace,
    AltEnter,
    /// Ctrl or Alt with an arrow: a move by word.
    WordLeft,
    WordRight,
    /// A function key, 1 to 12.
    F(u8),
    /// Text pasted between the terminal's paste marks. `cut` says bytes past
    /// the editor's bound were dropped.
    Paste {
        text: Vec<u8>,
        cut: bool,
    },
    /// The terminal's answer to a cursor position request, 1-based.
    CursorReport {
        row: u16,
        col: u16,
    },
    /// A well-formed sequence the editor has no use for. It is swallowed, so
    /// its bytes never land on the line.
    Unknown,
}
