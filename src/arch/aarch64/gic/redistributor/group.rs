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

//! GICR_IGROUPR0 and GICR_IGRPMODR0: moving one SGI or PPI into Group 0.

use super::constants::{GICR_IGROUPR0, GICR_IGRPMODR0};
use super::device::GicRedistributor;

impl GicRedistributor {
    /// Put SGI or PPI `irq` in Group 0 on this redistributor: IGROUPR0 and
    /// IGRPMODR0 both clear. With one security state, as a kernel with no
    /// EL3 under it sees, a Group 0 interrupt is signalled to EL1 as an FIQ.
    pub fn set_group0(&self, irq: u32) {
        if irq < 32 {
            let bit = 1u32 << irq;
            self.write_reg(GICR_IGRPMODR0, self.read_reg(GICR_IGRPMODR0) & !bit);
            self.write_reg(GICR_IGROUPR0, self.read_reg(GICR_IGROUPR0) & !bit);
        }
    }
}
