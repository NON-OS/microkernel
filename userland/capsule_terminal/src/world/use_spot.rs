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

//! Using a place: the console steps into the shell, the signboard opens its
//! panel, the others their pages; from E there, or a click arriving.

use nonos_scene::Spot;

use crate::world::guide::Step;
use crate::world::World;

impl World {
    /// Use the place the figure stands at: E there, or arriving where a
    /// click sent it.
    pub(in crate::world) fn use_spot(&mut self, spot: Spot) -> bool {
        match spot {
            Spot::Console => {
                self.guide.pass(Step::Console);
                self.open_door(true, nonos_libc::mk_uptime_ms());
            }
            s @ (Spot::Book | Spot::Door | Spot::Stall | Spot::Board) => self.open_page(s),
            Spot::Sign => {
                self.guide.pass(Step::Sign);
                self.panel.open = true;
            }
        }
        true
    }
}
