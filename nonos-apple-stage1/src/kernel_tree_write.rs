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

//! Writing the tree of the kernel: the root, the chosen and memory nodes, the
//! cores on their spin table, the timer and the SoC with its devices.

use crate::fdt_write::{FdtWriteError, FdtWriter};
use crate::kernel_tree::Plan;
use crate::kernel_tree_name::{hi_lo, reg2, Name};
use crate::machine::Machine;

/// AIC interrupt types and the timers' FIQ numbers in the AIC binding.
const AIC_FIQ: u32 = 1;
const TMR_HV_PHYS: u32 = 0;
const TMR_GUEST_PHYS: u32 = 2;
const TMR_GUEST_VIRT: u32 = 3;
const LEVEL_HIGH: u32 = 4;
const AIC_PHANDLE: u32 = 1;

/// The tree for `m`, written to `out` with its names gathered in `strings`.
/// Its length.
pub fn write(
    m: &Machine,
    plan: &Plan,
    out: &mut [u8],
    strings: &mut [u8],
) -> Result<usize, FdtWriteError> {
    let mut w = FdtWriter::new(out, strings)?;
    w.begin_node("")?;
    w.prop_u32("#address-cells", 2)?;
    w.prop_u32("#size-cells", 2)?;
    let soc = Name::new("apple,t", None);
    let mut soc = soc;
    soc.hex(u64::from(m.chip));
    w.prop_strings("compatible", &[soc.as_str(), "apple,arm-platform"])?;
    w.prop_u32("interrupt-parent", AIC_PHANDLE)?;

    let uart = m.uart.map(|(base, size)| (Name::new("/soc/serial", Some(base)), base, size));
    w.begin_node("chosen")?;
    if let Some((path, _, _)) = &uart {
        w.prop_strings("stdout-path", &[path.as_str()])?;
    }
    w.end_node()?;

    w.begin_node(Name::new("memory", Some(m.dram_base)).as_str())?;
    w.prop_strings("device_type", &["memory"])?;
    w.prop_cells("reg", &reg2(m.dram_base, m.dram_size))?;
    w.end_node()?;

    w.begin_node("reserved-memory")?;
    w.prop_u32("#address-cells", 2)?;
    w.prop_u32("#size-cells", 2)?;
    w.prop("ranges", &[])?;
    w.begin_node(Name::new("nonos-stage1", Some(plan.reserved.0)).as_str())?;
    w.prop_cells("reg", &reg2(plan.reserved.0, plan.reserved.1))?;
    w.prop("no-map", &[])?;
    w.end_node()?;
    w.end_node()?;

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

    w.begin_node("soc")?;
    w.prop_strings("compatible", &["simple-bus"])?;
    w.prop_u32("#address-cells", 2)?;
    w.prop_u32("#size-cells", 2)?;
    w.prop("ranges", &[])?;
    w.begin_node(Name::new("interrupt-controller", Some(m.aic.base)).as_str())?;
    match m.aic.revision {
        1 => w.prop_strings("compatible", &["apple,aic"])?,
        2 => w.prop_strings("compatible", &["apple,aic2"])?,
        _ => {
            let mut own = Name::new("apple,t", None);
            own.hex(u64::from(m.chip));
            own.push(b"-aic3");
            w.prop_strings("compatible", &[own.as_str(), "apple,t8122-aic3"])?
        }
    }
    w.prop_u32("#interrupt-cells", 3)?;
    w.prop("interrupt-controller", &[])?;
    if m.aic.revision == 1 {
        w.prop_cells("reg", &reg2(m.aic.base, m.aic.size))?;
    } else {
        let [a, b, c, d] = reg2(m.aic.base, m.aic.size);
        let [e, f, g, h] = reg2(m.aic.event, 4);
        w.prop_cells("reg", &[a, b, c, d, e, f, g, h])?;
        w.prop_strings("reg-names", &["core", "event"])?;
    }
    w.prop_u32("phandle", AIC_PHANDLE)?;
    w.end_node()?;
    if let Some((_, base, size)) = uart {
        w.begin_node(Name::new("serial", Some(base)).as_str())?;
        w.prop_strings("compatible", &["apple,s5l-uart"])?;
        w.prop_cells("reg", &reg2(base, size))?;
        w.end_node()?;
    }
    if let Ok(darts) = &m.darts {
        crate::kernel_tree_dart::write(&mut w, darts)?;
    }
    if let Some(wdt) = m.wdt {
        crate::kernel_tree_wdt::write(&mut w, wdt)?;
    }
    if let Some(smc) = m.smc {
        crate::kernel_tree_smc::write(&mut w, smc)?;
    }
    if let Some(Ok(mtp)) = &m.mtp {
        crate::kernel_tree_mtp::write(&mut w, mtp, &m.darts)?;
    }
    w.end_node()?;

    w.end_node()?;
    w.finish()
}
