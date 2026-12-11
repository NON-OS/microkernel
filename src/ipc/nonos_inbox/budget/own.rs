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


//! What each thread group has waiting in inboxes its own threads own.

use super::alloc::collections::BTreeMap;

/// The bytes each thread group has waiting in inboxes its own threads own,
/// across all of them.
pub(crate) struct Own {
    pub(super) groups: BTreeMap<u32, usize>,
}

impl Own {
    pub(crate) const fn new() -> Self {
        Self { groups: BTreeMap::new() }
    }

    pub(crate) fn held_by(&self, group: u32) -> usize {
        self.groups.get(&group).copied().unwrap_or(0)
    }

    pub(super) fn take(&mut self, group: u32, cost: usize) {
        let held = self.held_by(group);
        let left = held.saturating_sub(cost);
        if left == 0 {
            self.groups.remove(&group);
        } else {
            self.groups.insert(group, left);
        }
    }
}
