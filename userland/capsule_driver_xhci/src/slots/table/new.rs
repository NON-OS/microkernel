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

//! An empty slot table.

use super::types::{SlotTable, XHCI_SLOT_TABLE_LEN};
use alloc::vec::Vec;

impl SlotTable {
    pub fn new() -> Self {
        let empty = [false; XHCI_SLOT_TABLE_LEN];
        let owner = [0; XHCI_SLOT_TABLE_LEN];
        Self { allocated: empty, addressed: empty, owner, resources: Vec::new(), count: 0 }
    }
}
