// NONOS Operating System (AGPL-3.0-or-later)
//! The FDT writer, judged by the kernel's own parser (src/arch/fdt): a tree
//! written with an M5's RAM and AIC is accepted whole, and its memory and
//! AIC are found where they were written; every buffer too small for it is
//! refused without a panic; an unbalanced tree is refused.

use crate::arch::fdt::find::aic::{self, AicVersion};
use crate::arch::fdt::find::memory::{self, MemoryRange};
use crate::arch::fdt::parser::Fdt;
use crate::fdt_write::*;

const DRAM: u64 = 0x100_0000_0000;
const DRAM_SIZE: u64 = 24 << 30;
const AIC: u64 = 0x3_8100_0000;
const AIC_LEN: u64 = 0x1c_c000;
const AIC_EVENT: u64 = AIC + 0x4_0000;

fn hi_lo(v: u64) -> [u32; 2] {
    [(v >> 32) as u32, v as u32]
}

fn m5_tree(out: &mut [u8], strings: &mut [u8]) -> Result<usize, FdtWriteError> {
    let mut w = FdtWriter::new(out, strings)?;
    w.begin_node("")?;
    w.prop_u32("#address-cells", 2)?;
    w.prop_u32("#size-cells", 2)?;
    w.prop_strings("compatible", &["apple,j813", "apple,t8142", "apple,arm-platform"])?;
    w.begin_node(&format!("memory@{DRAM:x}"))?;
    w.prop_strings("device_type", &["memory"])?;
    let [bh, bl] = hi_lo(DRAM);
    let [sh, sl] = hi_lo(DRAM_SIZE);
    w.prop_cells("reg", &[bh, bl, sh, sl])?;
    w.end_node()?;
    w.begin_node("soc")?;
    w.prop_u32("#address-cells", 2)?;
    w.prop_u32("#size-cells", 2)?;
    w.prop("ranges", &[])?;
    w.prop_strings("compatible", &["simple-bus"])?;
    w.begin_node(&format!("interrupt-controller@{AIC:x}"))?;
    w.prop_strings("compatible", &["apple,t8142-aic3", "apple,t8122-aic3"])?;
    w.prop_u32("#interrupt-cells", 3)?;
    w.prop("interrupt-controller", &[])?;
    let [ah, al] = hi_lo(AIC);
    let [ch, cl] = hi_lo(AIC_LEN);
    let [eh, el] = hi_lo(AIC_EVENT);
    w.prop_cells("reg", &[ah, al, ch, cl, eh, el, 0, 4])?;
    w.prop_strings("reg-names", &["core", "event"])?;
    w.prop_u32("phandle", 1)?;
    w.end_node()?;
    w.end_node()?;
    w.end_node()?;
    w.finish()
}

mod round_trip;
