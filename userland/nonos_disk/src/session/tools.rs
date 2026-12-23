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

//! The hold of a fresh plan with a tools partition (adr/0024, copy): the
//! session stops before the store until the copy has landed or the
//! partition is dropped, so the table never names a region that was not
//! copied. Dropped, the data volume runs to the ESP again, as `Plan::new`
//! lays it with the same entropy; the list already zeroed then lies inside
//! the data volume, which formats over its header ring alone.

use alloc::vec::Vec;

use super::job::Job;
use super::marker::marker;
use super::queue_state::tail_jobs;
use super::step::Session;
use crate::layout::{Extent, Layout};
use crate::sink::SECTOR_SIZE;
use crate::tools::ToolsCopy;
use crate::writer::WriteError;

impl<'a> Session<'a> {
    // True when the next job waits on the tools partition.
    pub(crate) fn tools_due(&self) -> bool {
        self.tools_open && self.next == self.tail_from && self.offset == 0
    }

    // The partition the copy goes to, only while the session waits on it.
    pub(crate) fn tools_hold(&self) -> Option<Extent> {
        self.plan.layout.tools.filter(|_| self.tools_due())
    }

    // Takes the copy as landed: done, in the very partition, and its list
    // is what the read-back checks where the queue zeroed it. An update
    // queues no list (`tools_keep`).
    pub(crate) fn land_tools(&mut self, copy: &ToolsCopy) -> Result<(), WriteError> {
        if self.plan.keep {
            return self.land_kept(copy);
        }
        let tools = self.tools_hold().ok_or(WriteError::ToolsUndecided)?;
        let list = copy.landed_list(tools).ok_or(WriteError::ToolsUndecided)?;
        let at = self.list_job.ok_or(WriteError::ToolsUndecided)?;
        let job = self.jobs.get_mut(at).ok_or(WriteError::ToolsUndecided)?;
        if job.lba != tools.first || job.len() != list.len() {
            return Err(WriteError::ToolsUndecided);
        }
        *job = Job::owned(tools.first, list.to_vec());
        self.tools_open = false;
        Ok(())
    }

    // Lays the disk out without the tools partition, before its store.
    // Never for an update, which writes no table and no plan.
    pub(crate) fn drop_tools(&mut self) -> Result<(), WriteError> {
        if self.plan.keep || self.tools_hold().is_none() {
            return Err(WriteError::ToolsUndecided);
        }
        let l = self.plan.layout;
        let sectors = l.esp.first.checked_sub(l.data.first).ok_or(WriteError::ToolsUndecided)?;
        self.plan.layout = Layout { data: Extent::new(l.data.first, sectors), tools: None, ..l };
        self.plan.ids = self.plan.ids.for_layout(&self.plan.layout);
        self.jobs.truncate(self.tail_from);
        self.table_from = tail_jobs(&self.plan, &mut self.jobs);
        self.total = self.jobs.iter().map(|j| j.len() as u64).sum();
        self.tools_open = false;
        Ok(())
    }

    // The sectors only this install writes, with their bytes: the marker
    // over sector 0, both GPT headers carrying the disk GUID, and the first
    // sector of each array carrying the partition GUIDs. Two of them are
    // on the disk from the first table write on, so one lost sector is
    // told from another disk. An update writes none, and has none.
    pub(crate) fn witnesses(&self) -> Vec<(u64, [u8; SECTOR_SIZE])> {
        if self.plan.keep {
            return Vec::new();
        }
        let mut out = alloc::vec![(0, marker(&self.plan.ids))];
        let l = &self.plan.layout;
        let tail = self.jobs.get(self.table_from..).unwrap_or_default();
        for lba in [l.backup_array_lba, l.backup_header_lba, 2, 1] {
            let first =
                tail.iter().find(|j| j.lba == lba).and_then(|j| j.bytes().get(..SECTOR_SIZE));
            if let Some(Ok(sector)) = first.map(<[u8; SECTOR_SIZE]>::try_from) {
                out.push((lba, sector));
            }
        }
        out
    }
}
