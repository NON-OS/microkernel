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
}
