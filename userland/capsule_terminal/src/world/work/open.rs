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

//! The pages a place opens over the street, together: which is open, and
//! opening the one a place shows.

use nonos_scene::Spot;

use crate::world::World;

impl World {
    /// Open the page `spot` shows: the almanac, the door's list, the market
    /// or the jobs board. Walking stops under it.
    pub(in crate::world) fn open_page(&mut self, spot: Spot) {
        self.held.clear();
        match spot {
            Spot::Book => self.book.open(),
            Spot::Door => self.rooms.open(),
            Spot::Stall => self.shop.open(),
            Spot::Board => self.work.board.open(),
            Spot::Console | Spot::Sign => {}
        }
    }

    /// Close every page, as stepping into the console does: the shell
    /// comes up clear of anything left open over the street.
    pub(in crate::world) fn close_pages(&mut self) {
        self.book.open = false;
        self.shop.open = false;
        self.rooms.open = false;
        self.work.board.open = false;
        self.panel.open = false;
    }

    /// A page is open, and takes the keys.
    pub(in crate::world) fn paged(&self) -> bool {
        self.book.open || self.shop.open || self.rooms.open || self.work.board.open
    }

    /// Anything is drawn over the street: a page or the signboard's panel.
    pub(in crate::world) fn overlaid(&self) -> bool {
        self.panel.open || self.paged()
    }
}
