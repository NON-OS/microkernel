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

//! The cycle bit of a TRB set.

use super::base::Trb;
use crate::constants::TRB_CYCLE;
impl Trb {
    pub fn set_cycle(&mut self, cycle: bool) {
        if cycle {
            self.d3 |= TRB_CYCLE;
        } else {
            self.d3 &= !TRB_CYCLE;
        }
    }
}
