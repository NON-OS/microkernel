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

//! The door's keys: up and down pick (W and S as well), Enter opens the
//! picked one and lists again, so what opened shows lit; E or Esc steps
//! back from the door.

use nonos_app_skeleton::{KEY_DOWN, KEY_ENTER, KEY_ESC, KEY_UP};

use super::{call, Rooms};
use crate::world::book::Turn;

impl Rooms {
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
            (KEY_DOWN, _) | (_, Some('s')) if self.row + 1 < self.rooms.len() => {
                self.row += 1;
                Turn::Moved
            }
            (KEY_ENTER, _) if self.row < self.rooms.len() => {
                self.said = match call::launch(&self.rooms[self.row].label) {
                    Ok((_, words)) => words,
                    Err(why) => why.as_bytes().to_vec(),
                };
                self.relist();
                Turn::Moved
            }
            _ => Turn::Nothing,
        }
    }
}
