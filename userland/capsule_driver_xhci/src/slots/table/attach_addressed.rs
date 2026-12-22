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

//! The resources of an addressed slot put in the table.

use super::super::SlotResources;
use super::types::SlotTable;

impl SlotTable {
    pub fn attach_addressed(&mut self, resources: SlotResources, max_slots: u8) -> bool {
        let slot_id = resources.slot_id;
        if !self.is_allocated(slot_id, max_slots) || self.is_addressed(slot_id, max_slots) {
            return false;
        }
        self.addressed[slot_id as usize] = true;
        self.resources.push(resources);
        true
    }
}
