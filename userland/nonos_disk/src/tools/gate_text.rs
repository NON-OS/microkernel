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

//! Why a target takes no tools partition, in the words both installers
//! print.

use core::fmt;

use super::gate::ToolsRefusal;

impl fmt::Display for ToolsRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ToolsRefusal::Unmeasured(e) => write!(f, "the kernel gave no measurement ({e})"),
            ToolsRefusal::OtherKernel => f.write_str("the kernel written is not the one running"),
            ToolsRefusal::KeptUnknown => f.write_str("the kernel names no disk it runs from"),
            ToolsRefusal::TargetUncoded => f.write_str("the kernel cannot name the disk chosen"),
            ToolsRefusal::SharesKept => {
                f.write_str("the disk shares the driver of the running one")
            }
        }
    }
}
