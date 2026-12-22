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

//! The address of the event ring's dequeue position, as ERDP names it.

use super::state::EventRing;
use crate::constants::TRB_BYTES;
impl EventRing {
    pub fn current_dequeue_phys(&self) -> u64 {
        self.segment.phys() + (self.dequeue_index as u64) * (TRB_BYTES as u64)
    }
}
