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

//! The install a person started: its session, its copy, its target and
//! the witness of the disk. The first error ends it: every later step
//! answers it again and writes nothing.

use super::planned::{NoTools, Planned};
use super::progress::Toolchains;
use super::target::InstallTarget;
use super::witness::Witness;
use crate::session::{Attempt, Session};
use crate::tools::{ToolsCopy, ToolsPlan};
use crate::writer::WriteError;

pub(super) enum Tools {
    Planned(ToolsPlan),
    Copying(ToolsCopy),
    Copied,
    Without(NoTools),
    /// Taken for a step, or lost with the error that ended the install.
    Spent,
}

pub struct Install<'a, T: InstallTarget> {
    pub(super) session: Session<'a>,
    pub(super) tools: Tools,
    pub(super) target: T,
    pub(super) witness: Witness,
    // The scan checks are made again before the first write alone.
    pub(super) checked: bool,
    pub(super) failed: Option<WriteError>,
}

impl<'a, T: InstallTarget> Install<'a, T> {
    /// Refused before any write when the region does not go with the
    /// plan: a fresh plan with a tools partition needs its region, and
    /// any other plan none.
    pub fn new(planned: Planned<'a>, target: T) -> Result<Install<'a, T>, WriteError> {
        let plan = planned.plan;
        let wants = !plan.keep && plan.layout.tools.is_some();
        let tools = match (wants, planned.tools, planned.without) {
            (true, Some(region), None) => Tools::Planned(region),
            (false, None, Some(why)) => Tools::Without(why),
            _ => return Err(WriteError::ToolsUndecided),
        };
        let witness = Witness::new(target.print(), plan.layout.total_sectors);
        let session = Session::new(plan);
        Ok(Install { session, tools, target, witness, checked: false, failed: None })
    }

    /// For a screen: the plan, the counts, whether a stop is safe.
    pub fn session(&self) -> &Session<'a> {
        &self.session
    }

    /// The target, whose sink the read-back reads.
    pub fn target_mut(&mut self) -> &mut T {
        &mut self.target
    }

    /// The target, once the install is over.
    pub fn into_target(self) -> T {
        self.target
    }

    /// Bytes the disk took, the copy included.
    pub fn written_bytes(&self) -> u64 {
        self.witness.written
    }

    /// Whether any write was sent to the disk, one that failed included.
    pub fn sent_any(&self) -> bool {
        self.witness.written > 0 || self.witness.tried.is_some()
    }

    /// The error that ended the install, which every later step answers.
    pub fn stopped(&self) -> Option<WriteError> {
        self.failed
    }

    /// What became of the toolchains so far.
    pub fn toolchains(&self) -> Toolchains {
        match self.tools {
            Tools::Copied => Toolchains::Copied,
            Tools::Without(why) => Toolchains::Without(why),
            Tools::Planned(_) | Tools::Copying(_) | Tools::Spent => Toolchains::Pending,
        }
    }

    /// The request the install was on: the copy while it runs or after it
    /// failed, else the last of the session.
    pub fn last_attempt(&self) -> Option<Attempt> {
        match self.tools {
            Tools::Copying(_) => Some(Attempt::Tools),
            _ => self.session.last_attempt(),
        }
    }
}
