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

//! The hotel's door: the machine's apps, tools and installed apps,
//! as the desktop shell lists them (OP_LAUNCH_LIST), the open ones lit.
//! Enter opens the picked one the way the menus do (OP_LAUNCH), and the
//! shell's own words come back under the list. The desktop shell decides
//! everything: an installed app gets its consent prompt, never a launch by
//! name alone. Only a Terminal with a window on the desktop is answered.

pub(crate) mod call;
mod keys;
mod paint;

use alloc::vec::Vec;

/// One thing behind the door.
pub struct Room {
    /// 1 an app, 2 a tool, 3 an installed app.
    pub kind: u8,
    pub open: bool,
    pub label: Vec<u8>,
}

#[derive(Default)]
pub struct Rooms {
    pub open: bool,
    rooms: Vec<Room>,
    row: usize,
    /// What the shell said to the last launch, or why the list is empty.
    said: Vec<u8>,
}

impl Rooms {
    pub fn open(&mut self) {
        (self.open, self.row) = (true, 0);
        self.said.clear();
        self.relist();
    }

    /// Ask for the list again, keeping the picked row where it can be.
    fn relist(&mut self) {
        match call::list() {
            Ok(rooms) => self.rooms = rooms,
            Err(why) => (self.rooms, self.said) = (Vec::new(), why.as_bytes().to_vec()),
        }
        self.row = self.row.min(self.rooms.len().saturating_sub(1));
    }
}
