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

//! What a session asks of a finished copy before it writes the table.

use super::copy::ToolsCopy;
use super::phase::Phase;
use crate::layout::Extent;
use crate::sink::SECTOR_SIZE;

impl ToolsCopy {
    // Body bytes the copy writes and reads back, all told.
    pub(crate) fn total_bytes(&self) -> u64 {
        self.total
    }

    // The list the copy wrote and read back, when it is done and went to
    // exactly `tools`; `None` otherwise.
    pub(crate) fn landed_list(&self, tools: Extent) -> Option<&[u8]> {
        let bytes = tools.sectors.checked_mul(SECTOR_SIZE as u64)?;
        let here = self.first == tools.first && self.partition == bytes;
        (self.phase == Phase::Done && here).then_some(self.plan.list.as_slice())
    }
}

// A copy at `first` over `sectors` whose list is `list`, done or not.
#[cfg(test)]
pub(crate) fn copy_at(
    list: alloc::vec::Vec<u8>,
    first: u64,
    sectors: u64,
    done: bool,
) -> ToolsCopy {
    let len = list.len() as u64;
    let plan = super::plan::ToolsPlan { bundles: alloc::vec::Vec::new(), list, len };
    let phase = if done { Phase::Done } else { Phase::ListHead };
    let partition = sectors * SECTOR_SIZE as u64;
    let (hashes, buf) = (alloc::vec::Vec::new(), alloc::vec::Vec::new());
    ToolsCopy { plan, first, partition, phase, hashes, buf, done: 0, total: 0 }
}
