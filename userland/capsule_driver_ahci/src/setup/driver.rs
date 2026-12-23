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

//! The driver once it came up: its broker handles, the ABAR, the controller
//! read, and the port it serves.

use crate::constants::MAX_PORTS;
use crate::controller::{ControllerInfo, PortInfo};
use crate::engine::Port;
use crate::handles::BrokerHandles;
use crate::regs::Regs;

pub struct Driver {
    pub handles: BrokerHandles,
    pub regs: Regs,
    pub info: ControllerInfo,
    pub ports: [PortInfo; MAX_PORTS],
    pub block: Option<Port>,
}

impl Drop for Driver {
    /// Stop the served port and leave its regions to the release, which
    /// frees them once it reads Bus Master back off (`retire`). This runs
    /// before the fields drop: `handles` releases the claim, and the port's
    /// regions, freed by then, must not be given back a second time.
    fn drop(&mut self) {
        if let Some(port) = self.block.take() {
            crate::engine::retire(port, self.regs);
        }
    }
}
