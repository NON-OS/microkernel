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

//! Text pasted into a line: one line of what can be read, as an address
//! bar takes it. Line breaks go; a tab is a space; every other control
//! character goes, and so does each character that is not drawn or that
//! turns the text around (a bidi override or isolate, a joiner, a blank;
//! shell/host_shown.rs `hidden`), so a pasted address reads as it goes.

use alloc::string::String;

use crate::browser::shell::host_shown::hidden;

/// `bytes` pasted, on one line, with nothing in it that is not read.
pub fn pasted(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .chars()
        .filter_map(|c| match c {
            '\t' => Some(' '),
            c if c.is_control() || hidden(c) => None,
            c => Some(c),
        })
        .collect()
}
