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

//! The resources of a slot taken out of the table.

use super::super::SlotResources;
use super::types::SlotTable;
use super::valid::valid;

impl SlotTable {
    pub fn take_resources(&mut self, slot_id: u8, max_slots: u8) -> Option<SlotResources> {
        if !valid(slot_id, max_slots) {
            return None;
        }
        self.addressed[slot_id as usize] = false;
        let idx = self.resources.iter().position(|r| r.slot_id == slot_id)?;
        Some(self.resources.swap_remove(idx))
    }
}
