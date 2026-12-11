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

//! The tree of the kernel: the cores, each on its slot of the stage spin
//! table, and the four interrupts of the architected timer as the FIQs of the AIC.

use crate::fdt_write::{FdtWriteError, FdtWriter};
use crate::kernel_tree::Plan;
use crate::kernel_tree_name::{hi_lo, Name};
use crate::machine::Machine;

const AIC_FIQ: u32 = 1;
const TMR_HV_PHYS: u32 = 0;
const TMR_GUEST_PHYS: u32 = 2;
const TMR_GUEST_VIRT: u32 = 3;
const LEVEL_HIGH: u32 = 4;

/// The `cpus` and `timer` nodes.
pub(crate) fn write(w: &mut FdtWriter<'_>, m: &Machine, plan: &Plan) -> Result<(), FdtWriteError> {
    w.begin_node("cpus")?;
    w.prop_u32("#address-cells", 2)?;
    w.prop_u32("#size-cells", 0)?;
    for (i, cpu) in m.cpus[..m.cpu_count].iter().flatten().enumerate() {
        w.begin_node(Name::new("cpu", Some(cpu.mpidr)).as_str())?;
        w.prop_strings("device_type", &["cpu"])?;
        w.prop_strings("compatible", &["apple,arm-cpu", "arm,armv8"])?;
        w.prop_cells("reg", &hi_lo(cpu.mpidr))?;
        w.prop_strings("enable-method", &["spin-table"])?;
        let slot = plan.spin_table.checked_add(8 * i as u64).ok_or(FdtWriteError::Malformed)?;
        w.prop_cells("cpu-release-addr", &hi_lo(slot))?;
        w.end_node()?;
    }
    w.end_node()?;

    w.begin_node("timer")?;
    w.prop_strings("compatible", &["arm,armv8-timer"])?;
    // Secure physical, non-secure physical, virtual, hypervisor physical,
    // the order the binding gives. EL1 has no secure timer of its own on
    // these cores, so its slot names the physical one too.
    w.prop_cells(
        "interrupts",
        &[
            AIC_FIQ,
            TMR_GUEST_PHYS,
            LEVEL_HIGH,
            AIC_FIQ,
            TMR_GUEST_PHYS,
            LEVEL_HIGH,
            AIC_FIQ,
            TMR_GUEST_VIRT,
            LEVEL_HIGH,
            AIC_FIQ,
            TMR_HV_PHYS,
            LEVEL_HIGH,
        ],
    )?;
    w.end_node()?;
    Ok(())
}
