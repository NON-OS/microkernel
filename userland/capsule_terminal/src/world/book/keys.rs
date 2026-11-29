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

//! The almanac's keys: left and right turn the chapter, up and down pick a
//! command (the walking keys do the same), Enter takes the picked command
//! to the console, and E or Esc closes the book.

use nonos_app_skeleton::{KEY_DOWN, KEY_ENTER, KEY_ESC, KEY_LEFT, KEY_RIGHT, KEY_UP};

use super::{Book, CHAPTERS};

/// What a key did to the book.
#[derive(PartialEq, Eq)]
pub enum Turn {
    Moved,
    Closed,
    /// The picked command was taken; the console is to be entered.
    Took,
    Nothing,
}

impl Book {
    pub fn key(&mut self, code: u32) -> Turn {
        let ch = char::from_u32(code).map(|c| c.to_ascii_lowercase());
        let rows = self.rows().len();
        match (code, ch) {
            (KEY_ESC, _) | (_, Some('e')) => {
                self.open = false;
                Turn::Closed
            }
            (KEY_LEFT, _) | (_, Some('a')) => self.turn(CHAPTERS.len() - 1),
            (KEY_RIGHT, _) | (_, Some('d')) => self.turn(1),
            (KEY_UP, _) | (_, Some('w')) if self.row > 0 => {
                self.row -= 1;
                Turn::Moved
            }
            (KEY_DOWN, _) | (_, Some('s')) if self.row + 1 < rows => {
                self.row += 1;
                Turn::Moved
            }
            (KEY_ENTER, _) => match self.rows().get(self.row) {
                Some(r) => {
                    let mut line = r.0.to_vec();
                    line.push(b' ');
                    (self.typed, self.open) = (Some(line), false);
                    Turn::Took
                }
                None => Turn::Nothing,
            },
            _ => Turn::Nothing,
        }
    }

    fn turn(&mut self, by: usize) -> Turn {
        (self.chapter, self.row) = ((self.chapter + by) % CHAPTERS.len(), 0);
        Turn::Moved
    }
}
