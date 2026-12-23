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

//! The global registers of an HBA, read once: CAP, GHC, PI, VS and CAP2.

use super::ports::port_count;
use crate::constants::{HBA_CAP, HBA_CAP2, HBA_GHC, HBA_PI, HBA_VS};
use crate::regs::Regs;

#[derive(Debug, Clone, Copy)]
pub struct ControllerInfo {
    pub cap: u32,
    pub ghc: u32,
    pub pi: u32,
    pub version: u32,
    pub cap2: u32,
    /// Port slots from 0 a walk covers: CAP.NP + 1, or up to the highest
    /// PI bit when that lies above (`ports::port_count`).
    pub port_count: u8,
}

impl ControllerInfo {
    pub fn read(regs: Regs) -> Self {
        // SAFETY: `regs` maps this controller's ABAR, which holds every
        // global register read here.
        let r = |off: u32| unsafe { regs.r32(off) };
        let (cap, pi) = (r(HBA_CAP), r(HBA_PI));
        let (ghc, version, cap2) = (r(HBA_GHC), r(HBA_VS), r(HBA_CAP2));
        Self { cap, ghc, pi, version, cap2, port_count: port_count(cap, pi) }
    }
}
