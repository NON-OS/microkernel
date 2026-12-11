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

//! The device tree the stage hands the kernel: the machine `machine::read`
//! found, written in the bindings the finders of the kernel read, so nothing
//! Apple-specific is left for the kernel to decode but the AIC itself.
//!
//! Every core is started by the stage and parked on a spin table, so each
//! CPU node names `spin-table` and its own 64-bit release slot, and the
//! the pages of the stage (its image, the spin table, this tree) are reserved, never
//! handed to the allocator of the kernel. The timer is written as the AIC binding
//! writes it, three cells naming a FIQ: the kernel reads the number of a FIQ n as
//! its per-CPU line 16 + n, and ticks on the physical timer of EL1, FIQ 2.

use crate::fdt_write::{FdtWriteError, FdtWriter};
use crate::machine::Machine;

/// AIC interrupt types and the timers' FIQ numbers in the AIC binding.
const AIC_FIQ: u32 = 1;
const TMR_HV_PHYS: u32 = 0;
const TMR_GUEST_PHYS: u32 = 2;
const TMR_GUEST_VIRT: u32 = 3;
const LEVEL_HIGH: u32 = 4;
const AIC_PHANDLE: u32 = 1;

/// What the stage decided about memory before writing the tree.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    /// The pages of the stage, spin table and tree among them.
    pub reserved: (u64, u64),
    /// Core `i` of the list of the machine waits on `spin_table + 8 * i`.
    pub spin_table: u64,
}

/// A node name, `prefix@hex`, in a fixed buffer.
pub(crate) struct Name {
    buf: [u8; 48],
    len: usize,
}

impl Name {
    pub(crate) fn new(prefix: &str, unit: Option<u64>) -> Self {
        let mut n = Name { buf: [0; 48], len: 0 };
        n.push(prefix.as_bytes());
        if let Some(addr) = unit {
            n.push(b"@");
            n.hex(addr);
        }
        n
    }

    fn push(&mut self, bytes: &[u8]) {
        let end = (self.len + bytes.len()).min(self.buf.len());
        let take = end - self.len;
        self.buf[self.len..end].copy_from_slice(&bytes[..take]);
        self.len = end;
    }

    /// Lower-case hex without leading zeros, as unit addresses are written.
    fn hex(&mut self, v: u64) {
        let digits = (64 - v.leading_zeros()).div_ceil(4).max(1);
        for i in (0..digits).rev() {
            let d = ((v >> (i * 4)) & 0xf) as u8;
            self.push(&[if d < 10 { b'0' + d } else { b'a' + d - 10 }]);
        }
    }

    pub(crate) fn as_str(&self) -> &str {
        // Only ASCII is ever pushed.
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

fn hi_lo(v: u64) -> [u32; 2] {
    [(v >> 32) as u32, v as u32]
}

pub(crate) fn reg2(a: u64, s: u64) -> [u32; 4] {
    let ([ah, al], [sh, sl]) = (hi_lo(a), hi_lo(s));
    [ah, al, sh, sl]
}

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
