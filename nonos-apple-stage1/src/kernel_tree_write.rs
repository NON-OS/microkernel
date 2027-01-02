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
use crate::kernel_tree_name::{reg2, Name};
use crate::machine::Machine;

/// AIC interrupt types and the timers' FIQ numbers in the AIC binding.
pub(crate) const AIC_PHANDLE: u32 = 1;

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
    let mut cuts = [0u8; 96];
    let live = plan.cuts.iter().filter(|c| **c != 0).zip(cuts.chunks_exact_mut(8));
    let n = live.map(|(c, out)| out.copy_from_slice(&c.to_be_bytes())).count();
    if n > 0 {
        w.prop("nonos,mmu-cuts", &cuts[..n * 8])?;
    }
    if plan.seed != [0; 32] {
        w.prop("rng-seed", &plan.seed)?;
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
    // CTRR C, read only to the secondary cores: no kernel write may land
    // there (m1n1 reserves it too). Its upper bound is its last page.
    let [lwr, upr, ..] = plan.cuts;
    if lwr != 0 && upr >= lwr {
        w.begin_node(Name::new("apple-ctrr", Some(lwr)).as_str())?;
        w.prop_cells("reg", &reg2(lwr, upr.saturating_add(0x1000) - lwr))?;
        w.prop("no-map", &[])?;
        w.end_node()?;
    }
    w.end_node()?;

    crate::kernel_tree_cpus::write(&mut w, m, plan)?;

    w.begin_node("soc")?;
    w.prop_strings("compatible", &["simple-bus"])?;
    w.prop_u32("#address-cells", 2)?;
    w.prop_u32("#size-cells", 2)?;
    w.prop("ranges", &[])?;
    crate::kernel_tree_aic::write(&mut w, m)?;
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
        crate::kernel_tree_smc::write(&mut w, smc, m.smc_region)?;
    }
    match &m.mtp {
        Some(Ok(mtp)) => {
            if !crate::kernel_tree_mtp::write(&mut w, mtp, m.mtp_range, &m.darts)? {
                crate::kernel_tree_mtp::left_out(&mut w, 2)?;
            }
        }
        Some(Err(_)) => crate::kernel_tree_mtp::left_out(&mut w, 1)?,
        None => {}
    }
    crate::kernel_tree_power::write(&mut w, &m.power)?;
    w.end_node()?;

    w.end_node()?;
    w.finish()
}
