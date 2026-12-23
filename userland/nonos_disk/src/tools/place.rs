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

//! Where each transfer of a tools copy lands, held inside the partition,
//! and what a copy leaves when it fails with the list half done.
//!
//! Every sector here is a 512-byte sector of `BlockSink`, whatever block
//! the device has: the sink turns them into its own blocks (sink.rs).

use nonos_toolchain_bundle::LIST_LEN;

use super::copy::ToolsCopy;
use super::error::ToolsError;
use super::phase::Phase;
use super::plan::Bundle;
use crate::sink::{BlockSink, SECTOR_SIZE};

impl ToolsCopy {
    pub(super) fn bundle(&self, b: usize) -> Result<Bundle, ToolsError> {
        self.plan.bundles.get(b).copied().ok_or(ToolsError::Overflow)
    }

    /// The sector of a transfer of `len` bytes at `offset` bytes into the
    /// partition, refused when it would reach past the partition or does
    /// not start and end on a sector, since a sector address cannot carry
    /// the rest.
    pub(super) fn place(&self, offset: u64, len: usize) -> Result<u64, ToolsError> {
        let len = u64::try_from(len).map_err(|_| ToolsError::Overflow)?;
        let end = offset.checked_add(len).ok_or(ToolsError::Overflow)?;
        let sector = SECTOR_SIZE as u64;
        let off_sector = !offset.is_multiple_of(sector) || !end.is_multiple_of(sector);
        if end > self.partition || off_sector {
            return Err(ToolsError::Outside { offset });
        }
        self.first.checked_add(offset / SECTOR_SIZE as u64).ok_or(ToolsError::Overflow)
    }

    /// The phase after bundle `b` is read back.
    pub(super) fn after(&self, b: usize) -> Phase {
        match b.checked_add(1).filter(|&n| n < self.plan.bundles.len()) {
            Some(n) => Phase::Body { b: n, offset: 0 },
            None => Phase::ListTail,
        }
    }

    /// The first sector of the list zeroed again, for a copy that failed
    /// where it may hold a list: a clear that did not land, a flush that
    /// failed, or a list read back other than it was sent. Best effort: a
    /// target that refuses this too refused the step before it.
    pub(super) fn unlist(&mut self, sink: &mut dyn BlockSink) {
        let Ok(head) = self.place(0, SECTOR_SIZE) else { return };
        if sink.write_at(head, &[0u8; SECTOR_SIZE]).is_ok() {
            let _ = sink.flush();
        }
    }
}

const _: () = assert!(LIST_LEN.is_multiple_of(SECTOR_SIZE));
