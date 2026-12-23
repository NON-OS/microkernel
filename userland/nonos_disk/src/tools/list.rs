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

//! The list of the region: its first sector zeroed before any bundle byte,
//! and the list written after every bundle has read back, its first sector
//! last. The first sector holds the magic and the count, so a list cut off
//! anywhere before that write is no list (adr/0024, region, "On an
//! installed disk").

use nonos_toolchain_bundle::LIST_LEN;

use super::clear::zero_head;
use super::copy::ToolsCopy;
use super::error::ToolsError;
use super::phase::Phase;
use crate::sink::{BlockSink, SECTOR_SIZE};

impl ToolsCopy {
    // The first sector alone: the kernel refuses a list without its magic,
    // whatever the sectors after it hold.
    pub(super) fn clear(&mut self, sink: &mut dyn BlockSink) -> Result<Phase, ToolsError> {
        zero_head(sink, self.place(0, SECTOR_SIZE)?)?;
        Ok(Phase::Body { b: 0, offset: 0 })
    }

    /// Every sector of the list but the first, flushed before the first.
    pub(super) fn list_tail(&mut self, sink: &mut dyn BlockSink) -> Result<Phase, ToolsError> {
        let tail = self.plan.list.get(SECTOR_SIZE..LIST_LEN).ok_or(ToolsError::Overflow)?;
        sink.write_at(self.place(SECTOR_SIZE as u64, tail.len())?, tail)?;
        sink.flush()?;
        Ok(Phase::ListHead)
    }

    // The read-back in the same step, so no copy left between steps has a
    // first sector down unread.
    pub(super) fn list_head(&mut self, sink: &mut dyn BlockSink) -> Result<Phase, ToolsError> {
        let head = self.plan.list.get(..SECTOR_SIZE).ok_or(ToolsError::Overflow)?;
        sink.write_at(self.place(0, head.len())?, head)?;
        sink.flush()?;
        self.check_list(sink)
    }

    fn check_list(&mut self, sink: &mut dyn BlockSink) -> Result<Phase, ToolsError> {
        let mut got = [0u8; LIST_LEN];
        sink.read_at(self.place(0, LIST_LEN)?, &mut got)?;
        let want = self.plan.list.get(..LIST_LEN).ok_or(ToolsError::Overflow)?;
        if let Some(bad) = got.iter().zip(want).position(|(a, w)| a != w) {
            let sector = u64::try_from(bad / SECTOR_SIZE).map_err(|_| ToolsError::Overflow)?;
            return Err(ToolsError::Mismatch { lba: self.first.saturating_add(sector) });
        }
        Ok(Phase::Done)
    }
}
