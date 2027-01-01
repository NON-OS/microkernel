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

//! A DART the set may use (set.rs): probed at boot, reset on first use.

use super::geometry::{self, Geometry};
use super::left::Left;
use super::regs::{PARAMS3, PARAMS4, PROTECT, PROTECT_TTBR_TCR};
use super::unit::{Dart, DartError, DartRegs};

pub struct Unit<R: DartRegs + Copy> {
    /// What a device `iommus` names the DART by.
    pub phandle: u32,
    pub geometry: Geometry,
    pub(super) regs: R,
    /// The driver, once the DART has been reset for its first device.
    pub(super) dart: Option<Dart<R>>,
    /// What firmware had it doing, read before its first reset.
    pub left: Option<Left>,
}

impl<R: DartRegs + Copy> Unit<R> {
    /// Read the geometry of the DART and lock state; nothing is written. A DART
    /// firmware locked is refused: its streams are not the kernel to set.
    pub fn probe(phandle: u32, regs: R) -> Result<Self, DartError> {
        let geometry = geometry::from_params(regs.read32(PARAMS3), regs.read32(PARAMS4))
            .map_err(DartError::Geometry)?;
        if regs.read32(PROTECT) & PROTECT_TTBR_TCR != 0 {
            return Err(DartError::Locked);
        }
        Ok(Unit { phandle, geometry, regs, dart: None, left: None })
    }
}
