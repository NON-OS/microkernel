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

//! GICD_CTLR.DS: whether the GIC presents one security state, which decides
//! whether Group 0 is the kernel to use.

use super::constants::{CTLR_DS, GICD_CTLR};
use super::device::GicDistributor;

impl GicDistributor {
    /// Whether the GIC has one security state as this kernel sees it:
    /// GICD_CTLR.DS set, or no security extensions, which read the same. Only
    /// then is Group 0 the kernel to use; with two, Group 0 is the secure
    /// world and a non-secure write of ICC_IGRPEN0_EL1 is not the kernel
    /// to make.
    pub fn single_security_state(&self) -> bool {
        self.read_reg(GICD_CTLR) & CTLR_DS != 0
    }
}
