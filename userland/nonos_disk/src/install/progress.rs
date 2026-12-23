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

//! What one step of an install reports.

use alloc::boxed::Box;

use super::planned::NoTools;
use super::run::{Install, Tools};
use super::target::InstallTarget;
use crate::tools::ToolsRefusal;
use crate::writer::Receipt;

pub enum InstallProgress<'a> {
    /// Bytes of the session written so far, of its total.
    Writing { done: u64, total: u64 },
    /// Body bytes of the copy written and read back so far, of its total.
    Copying { done: u64, total: u64 },
    /// The copy is down, read back, and its list last.
    ToolsLanded,
    /// The gate refused at the copy: the table goes down without the
    /// tools partition.
    ToolsDropped(ToolsRefusal),
    /// An update cleared the list of its tools partition, for this reason,
    /// and goes on.
    ToolsCleared(NoTools),
    /// Every partition is complete and the partition table just went down.
    TableWritten,
    /// Flushed. The receipt is the last word.
    Done(Box<Receipt<'a>>),
}

/// What became of the toolchains.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toolchains {
    /// Not yet copied or dropped.
    Pending,
    Copied,
    Without(NoTools),
    /// The list of an update cleared, for this reason: none is served.
    Cleared(NoTools),
    /// An update that wrote into its tools partition and stopped before
    /// the list was settled, its ESP as it was: the old kernel boots, with
    /// no list or, on a disk that refused the clear too, the old one or
    /// the new one.
    Lost,
}

impl<T: InstallTarget> Install<'_, T> {
    /// What became of the toolchains so far.
    pub fn toolchains(&self) -> Toolchains {
        let unsettled = match self.session.plan().keep && self.sent_any() {
            true => Toolchains::Lost,
            false => Toolchains::Pending,
        };
        match self.tools {
            Tools::Copied => Toolchains::Copied,
            Tools::Without(why) => Toolchains::Without(why),
            Tools::Cleared(why) => Toolchains::Cleared(why),
            Tools::Planned(_) | Tools::Copying(_) | Tools::Clear(_) | Tools::Spent => unsettled,
        }
    }
}
