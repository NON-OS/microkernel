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

//! The tools partition at the hold of the session. The gate is asked
//! again: a pass starts the copy; a refusal drops the partition from the
//! table of an install, and clears the list of an update, which writes no
//! table (adr/0024, update). An update checks the disk is the one planned
//! before its first write here, and a copy that fails on what the stick
//! served clears the list and goes on: the toolchains are not needed to
//! boot. Any other failure ends the install or the update.

use super::planned::NoTools;
use super::progress::InstallProgress;
use super::run::{Install, Tools};
use super::target::InstallTarget;
use super::watched::Watched;
use crate::tools::{ToolsCopy, ToolsError, ToolsPlan, ToolsProgress, ToolsSource};
use crate::writer::WriteError;

impl<'a, T: InstallTarget> Install<'a, T> {
    pub(super) fn start_copy(
        &mut self,
        region: ToolsPlan,
    ) -> Result<InstallProgress<'a>, WriteError> {
        let tools = self.session.tools_hold().ok_or(WriteError::ToolsUndecided)?;
        let keep = self.session.plan().keep;
        if keep {
            self.session.check_kept(self.target.sink())?;
        }
        if let Err(why) = self.target.tools_gate(&self.session.plan().image) {
            if keep {
                return self.clear(NoTools::RefusedAtCopy(why));
            }
            self.session.drop_tools()?;
            self.tools = Tools::Without(NoTools::RefusedAtCopy(why));
            return Ok(InstallProgress::ToolsDropped(why));
        }
        let copy = ToolsCopy::new(region, tools.first, tools.sectors).map_err(WriteError::Tools)?;
        let total = copy.total_bytes();
        self.tools = Tools::Copying(copy);
        Ok(InstallProgress::Copying { done: 0, total })
    }

    pub(super) fn clear(&mut self, why: NoTools) -> Result<InstallProgress<'a>, WriteError> {
        self.tools = Tools::Clear(why);
        let mut sink = Watched { sink: self.target.sink(), witness: &mut self.witness };
        self.session.clear_kept(&mut sink)?;
        self.tools = Tools::Cleared(why);
        Ok(InstallProgress::ToolsCleared(why))
    }

    pub(super) fn copy_step(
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
            Err(e) if self.session.plan().keep && from_stick(e) => self.clear(NoTools::Unread(e)),
            Err(e) => {
                self.tools = Tools::Copying(copy);
                Err(WriteError::Tools(e))
            }
        }
    }
}

// A failure of what the running kernel served, never of the target.
fn from_stick(e: ToolsError) -> bool {
    match e {
        ToolsError::Read(..) | ToolsError::Root(_) => true,
        ToolsError::List(_)
        | ToolsError::Count
        | ToolsError::Bundle(..)
        | ToolsError::Region(_)
        | ToolsError::TooLarge { .. }
        | ToolsError::Sink(_)
        | ToolsError::Outside { .. }
        | ToolsError::Mismatch { .. }
        | ToolsError::Overflow => false,
    }
}
