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
//! are made again. At the hold of the session the tools partition is
//! copied, dropped or cleared (`step_tools.rs`). Every write, of the
//! session, the copy or the clear, goes through the witness (`witness.rs`).

use alloc::boxed::Box;

use super::progress::InstallProgress;
use super::run::{Install, Tools};
use super::target::InstallTarget;
use super::watched::Watched;
use crate::session::Progress;
use crate::tools::ToolsSource;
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
            Tools::Clear(why) if self.session.tools_due() => return self.clear(why),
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
}
