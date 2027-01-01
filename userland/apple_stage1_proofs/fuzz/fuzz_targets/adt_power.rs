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

//! An M5-shaped ADT with a table of power domains, damaged by the byte edits
//! of the input. Every register kept lies on a word inside a window of the
//! power manager, and the kernel reads the tree of the stage back as the same
//! registers.

#![no_main]

use std::sync::OnceLock;

use apple_stage1_proofs::adt::{Adt, Lineage};
use apple_stage1_proofs::arch::fdt::find::power as kernel_power;
use apple_stage1_proofs::arch::fdt::parser::Fdt;
use apple_stage1_proofs::fixture::*;
use apple_stage1_proofs::{kernel_tree, machine};
use libfuzzer_sys::fuzz_target;

const PLAN: kernel_tree::Plan = kernel_tree::Plan {
    reserved: (0x100_0000_0000, 0x40_0000),
    spin_table: 0x100_0010_0000,
    cuts: [0; 12],
    seed: [0; 32],
};

/// Ten domains, each under one or two before it, and both forms of `ps-regs`.
fn seed(grouped: bool) -> &'static [u8] {
    static SEEDS: [OnceLock<Vec<u8>>; 2] = [OnceLock::new(), OnceLock::new()];
    SEEDS[usize::from(grouped)].get_or_init(|| {
        let mut table = Vec::new();
        for i in 1..=10u8 {
            let mut e = [0u8; 48];
            (e[0], e[3], e[26]) = (u8::from(i == 4) << 4, if grouped { 0 } else { i }, i);
            (e[4], e[if grouped { 6 } else { 5 }]) = (i - 1, i / 2);
            (e[10], e[11], e[16], e[19]) = (i, i & 1, 8 * i, i & 1);
            e[32] = b'a' + i;
            table.extend(e);
        }
        let words = |v: &[u32]| v.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
        let gated = |name, v: &[u32]| node(name, vec![("clock-gates", words(v))], vec![]);
        let mut t = m5_tree();
        let io = at(&mut t, &["arm-io"]);
        io.children.extend([gated("mtp", &[10, 3]), gated("apcie", &[9])]);
        let pmgr = at(&mut t, &["arm-io", "pmgr"]);
        set(pmgr, "devices", table);
        let blocks = words(&[0, 0x100, 0, 1, 0x4000, 0]);
        set(pmgr, if grouped { "ps-groups" } else { "ps-regs" }, blocks);
        bytes(&t)
    })
}

fuzz_target!(|data: &[u8]| {
    let Some((&mode, edits)) = data.split_first() else { return };
    let mut blob = seed(mode & 1 == 1).to_vec();
    for e in edits.chunks_exact(3) {
        let at = usize::from(u16::from_le_bytes([e[0], e[1]])) % blob.len();
        blob[at] = e[2];
    }
    let Ok(adt) = Adt::new(&blob) else { return };
    let Ok(m) = machine::read(&adt) else { return };
    let kept: Vec<_> = m.power.iter().flatten().flat_map(|d| d.iter().flatten()).collect();
    let pmgr = Lineage::<8>::of(&adt, "/arm-io/pmgr").expect("the machine was read");
    let windows: Vec<(u64, u64)> = (0..blob.len()).map_while(|i| pmgr.reg(i).ok()).collect();
    for d in &kept {
        let inside = |(b, s): &(u64, u64)| d.reg >= *b && d.reg - b + 4 <= *s;
        assert!(d.reg % 4 == 0 && windows.iter().any(inside), "a register elsewhere");
    }
    let (mut out, mut strings) = (vec![0u8; 65536], vec![0u8; 4096]);
    let Ok(len) = kernel_tree::write(&m, &PLAN, &mut out, &mut strings) else { return };
    let fdt = Fdt::from_bytes(&out[..len]).expect("the tree the stage wrote parses");
    let k = kernel_power::find(&fdt).expect("the kernel refuses what the stage wrote");
    let read = k.domains[..k.count].iter().filter_map(|d| d.reg);
    assert!(read.eq(kept.iter().map(|d| d.reg)));
});
