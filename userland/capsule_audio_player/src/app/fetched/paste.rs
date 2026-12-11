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

//! Pasting an address from the clipboard into the Search field, and the
//! line the reader is told when it does not fit or cannot be read.

use nonos_app_skeleton::clipboard_paste_line;

use super::super::PlayerApp;
use crate::ui::search_key::{paste_query, Pasted};

const PASTE_CUT: &str = "Only the start of what was copied fits the field; copy a shorter address";
const PASTE_NONE: &str = "The clipboard holds no text to paste; copy the address, then paste again";
const PASTE_UNREACHED: &str = "The clipboard could not be read; type the address, or try again";

impl PlayerApp {
    /// Ctrl+V on the Search page: the first line of the clipboard onto the
    /// query.
    pub(in crate::app) fn paste(&mut self) {
        // Room for an address and more, so a longer one is seen as cut.
        let mut buf = [0u8; 2048];
        let said = match clipboard_paste_line(&mut buf) {
            Ok(Some(line)) => match paste_query(&mut self.ui.query, line.text) {
                Pasted::Whole => None,
                Pasted::Cut => Some(PASTE_CUT),
                Pasted::Empty => Some(PASTE_NONE),
            },
            Ok(None) => Some(PASTE_NONE),
            Err(_) => Some(PASTE_UNREACHED),
        };
        self.ui.scroll = 0;
        if said.is_some() {
            self.trouble = said;
        }
    }
}
