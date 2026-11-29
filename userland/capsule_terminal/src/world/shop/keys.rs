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

//! The counter's keys: up and down pick a listing (W and S as well), Enter
//! takes the order to the console, and E or Esc steps back from the stall.

use nonos_app_skeleton::{KEY_DOWN, KEY_ENTER, KEY_ESC, KEY_UP};

use super::Shop;
use crate::world::book::Turn;

impl Shop {
    pub fn key(&mut self, code: u32) -> Turn {
        let ch = char::from_u32(code).map(|c| c.to_ascii_lowercase());
        match (code, ch) {
            (KEY_ESC, _) | (_, Some('e')) => {
                self.open = false;
                Turn::Closed
            }
            (KEY_UP, _) | (_, Some('w')) if self.row > 0 => {
                self.row -= 1;
                Turn::Moved
            }
            (KEY_DOWN, _) | (_, Some('s')) if self.row + 1 < self.wares.len() => {
                self.row += 1;
                Turn::Moved
            }
            (KEY_ENTER, _) => match self.order() {
                Some(line) => {
                    (self.typed, self.open) = (Some(line), false);
                    Turn::Took
                }
                None => Turn::Nothing,
            },
            _ => Turn::Nothing,
        }
    }
}
