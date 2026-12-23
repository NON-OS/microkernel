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

//! The hold of an update over a tools partition (adr/0024, update): before
//! its first job the region is copied, or its list cleared, so the kernel
//! the update writes never meets a list of an earlier release. The list
//! settled is read back with the rest; it is never a job, since it went
//! down before the first one, and the queue of an update is unchanged.

use alloc::vec::Vec;

use super::job::Job;
use super::step::{Attempt, Session};
use crate::layout::Extent;
use crate::sink::{BlockSink, SECTOR_SIZE};
use crate::tools::{clear_list, ToolsCopy};
use crate::writer::WriteError;

impl<'a> Session<'a> {
    // The partition of an update that waits on it.
    fn kept_hold(&self) -> Result<Extent, WriteError> {
        self.tools_hold().filter(|_| self.plan.keep).ok_or(WriteError::ToolsUndecided)
    }

    // The disk is still the one the update was planned over: asked before
    // the first write of the copy or the clear, as the first job asks it.
    pub(crate) fn check_kept(&self, sink: &mut dyn BlockSink) -> Result<(), WriteError> {
        self.kept_hold()?;
        self.plan.check_update_target(sink)
    }

    // Takes a copy done in the very partition as the settled list.
    pub(super) fn land_kept(&mut self, copy: &ToolsCopy) -> Result<(), WriteError> {
        let tools = self.kept_hold()?;
        let list = copy.landed_list(tools).ok_or(WriteError::ToolsUndecided)?;
        self.settle(tools, list.to_vec())
    }

    // Clears the list of the partition, after the disk is checked, and
    // takes the zero first sector as the settled list.
    pub(crate) fn clear_kept(&mut self, sink: &mut dyn BlockSink) -> Result<(), WriteError> {
        let tools = self.kept_hold()?;
        self.plan.check_update_target(sink)?;
        self.last = Some(Attempt::Tools);
        clear_list(sink, tools).map_err(WriteError::Tools)?;
        self.settle(tools, alloc::vec![0u8; SECTOR_SIZE])
    }

    fn settle(&mut self, tools: Extent, list: Vec<u8>) -> Result<(), WriteError> {
        self.receipt_tail = Some(Job::owned(tools.first, list));
        self.tools_open = false;
        Ok(())
    }
}
