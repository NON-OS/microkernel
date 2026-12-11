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

//! The fault a DART records (unit.rs): its stream, code and device address,
//! read and cleared at once.

use super::regs::{error, ERROR, ERROR_ADDR_HI, ERROR_ADDR_LO};
use super::unit::{Dart, DartRegs, Fault};

impl<R: DartRegs> Dart<R> {
    /// The fault recorded, if any, cleared as it is read.
    pub fn fault(&self) -> Option<Fault> {
        let value = self.regs.read32(ERROR);
        let (stream, code) = error(value)?;
        let lo = u64::from(self.regs.read32(ERROR_ADDR_LO));
        let hi = u64::from(self.regs.read32(ERROR_ADDR_HI));
        self.regs.write32(ERROR, value);
        Some(Fault { stream, code, iova: (hi << 32) | lo })
    }
}
