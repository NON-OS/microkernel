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

//! One step of an install. Before the first write the checks of the scan
//! are made again. At the hold of the session the gate is asked again: a
//! pass starts the copy, a refusal drops the partition. Every write, of
//! the session or of the copy, goes through the witness (`witness.rs`).

use alloc::boxed::Box;

use super::planned::NoTools;
use super::progress::InstallProgress;
use super::run::{Install, Tools};
use super::target::InstallTarget;
use super::watched::Watched;
use crate::session::Progress;
use crate::tools::{ToolsCopy, ToolsPlan, ToolsProgress, ToolsSource};
use crate::writer::WriteError;

impl<'a, T: InstallTarget> Install<'a, T> {
    /// Up to `budget` bytes of the session, or one step of the copy.
    pub fn step(
        &mut self,
        source: &mut dyn ToolsSource,
        budget: usize,
    ) -> Result<InstallProgress<'a>, WriteError> {
        if let Some(e) = self.failed {
            return Err(e);
        }
        let stepped = self.advance(source, budget);
        if let Err(e) = stepped {
            // A read-back of the copy or a check of the session may meet
            // the disk swapped in before any write: the witness says which.
            if self.checked {
                self.witness.recheck(self.target.sink());
            }
            let e = match (self.witness.changed, self.witness.lost) {
                (true, _) => WriteError::TargetChanged,
                (false, Some(lba)) => WriteError::Mismatch { lba },
                (false, None) => e,
            };
            self.failed = Some(e);
            return Err(e);
        }
        stepped
    }

    fn advance(
        &mut self,
        source: &mut dyn ToolsSource,
        budget: usize,
    ) -> Result<InstallProgress<'a>, WriteError> {
        if !self.checked {
            self.target.check_disk()?;
            self.checked = true;
        }
        self.witness.candidates = self.session.witnesses();
        match core::mem::replace(&mut self.tools, Tools::Spent) {
            Tools::Planned(region) if self.session.tools_due() => return self.start_copy(region),
            Tools::Copying(copy) => return self.copy_step(copy, source),
            other => self.tools = other,
        }
        let mut sink = Watched { sink: self.target.sink(), witness: &mut self.witness };
        Ok(match self.session.step(&mut sink, budget)? {
            Progress::Writing { done, total } => InstallProgress::Writing { done, total },
            Progress::TableWritten => InstallProgress::TableWritten,
            Progress::Done(mut receipt) => {
                receipt.bytes_written = self.witness.written;
                InstallProgress::Done(Box::new(receipt))
            }
        })
    }

    fn start_copy(&mut self, region: ToolsPlan) -> Result<InstallProgress<'a>, WriteError> {
        let tools = self.session.tools_hold().ok_or(WriteError::ToolsUndecided)?;
        if let Err(why) = self.target.tools_gate(&self.session.plan().image) {
            self.session.drop_tools()?;
            self.tools = Tools::Without(NoTools::RefusedAtCopy(why));
            return Ok(InstallProgress::ToolsDropped(why));
        }
        let copy = ToolsCopy::new(region, tools.first, tools.sectors).map_err(WriteError::Tools)?;
        let total = copy.total_bytes();
        self.tools = Tools::Copying(copy);
        Ok(InstallProgress::Copying { done: 0, total })
    }

    fn copy_step(
        &mut self,
        mut copy: ToolsCopy,
        source: &mut dyn ToolsSource,
    ) -> Result<InstallProgress<'a>, WriteError> {
        let mut sink = Watched { sink: self.target.sink(), witness: &mut self.witness };
        let stepped = copy.step(source, &mut sink);
        match stepped {
            Ok(ToolsProgress::Copying { done, total }) => {
                self.tools = Tools::Copying(copy);
                Ok(InstallProgress::Copying { done, total })
            }
            Ok(ToolsProgress::Done) => {
                self.session.land_tools(&copy)?;
                self.tools = Tools::Copied;
                Ok(InstallProgress::ToolsLanded)
            }
            Err(e) => {
                self.tools = Tools::Copying(copy);
                Err(WriteError::Tools(e))
            }
        }
    }
}
