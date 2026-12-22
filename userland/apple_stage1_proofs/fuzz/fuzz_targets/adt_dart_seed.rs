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

//! The plan and the seed ADT of the adt_dart target: an M5 tree with its
//! DARTs and mappers, MTP and its DockChannel, and the watchdog.

use std::sync::OnceLock;

use apple_stage1_proofs::fixture::*;
use apple_stage1_proofs::kernel_tree::Plan;

/// Where the stage puts its pages and spin table; no Apple range to page
/// round and no `rng-seed`.
pub const PLAN: Plan = Plan {
    reserved: (0x100_0000_0000, 0x40_0000),
    spin_table: 0x100_0010_0000,
    cuts: [0; 12],
    seed: [0; 32],
};

/// The M5-shaped ADT the edits of an input damage.
pub fn seed() -> &'static [u8] {
    static SEED: OnceLock<Vec<u8>> = OnceLock::new();
    SEED.get_or_init(|| {
        let mapper = |n: &str, p: u32, s: u32| {
            let props = vec![
                ("compatible", strs(&["iommu-mapper"])),
                ("AAPL,phandle", u32v(p)),
                ("reg", u32v(s)),
            ];
            node(n, props, vec![])
        };
        let dart = |n: &str, at: u64, m: Vec<N>| {
            let props = vec![
                ("compatible", strs(&["dart,t8110"])),
                ("reg", u64s(&[at, 0x4000])),
                ("vm-base", u32v(0)),
            ];
            node(n, props, m)
        };
        let mut t = m5_tree();
        at(&mut t, &["arm-io"]).children.extend([
            dart("dart-usb0", 0x8f00_0000, vec![mapper("mapper-usb0", 0x50, 1)]),
            dart("dart-mtp", 0x7480_0000, vec![mapper("a", 0x51, 0), mapper("b", 0x52, 5)]),
        ]);
        // The shape of the M5: the DART window named among a DAPF and those of power.
        let mut inst = Vec::new();
        for k in [b"DART", b"DAPF", b"PSWR"] {
            inst.extend(k.iter().rev());
            inst.extend([0u8; 4]);
            inst.extend(k.iter());
            inst.extend([0u8; 4]);
        }
        let props = vec![
            ("compatible", strs(&["dart,t8110"])),
            ("reg", u64s(&[0x7500_0000, 0x4000, 0x7500_4000, 0x4000, 0x7500_8000, 0x4000])),
            ("vm-base", u32v(0)),
            ("instance", inst),
        ];
        at(&mut t, &["arm-io"]).children.push(node(
            "dart-disp0",
            props,
            vec![mapper("c", 0x53, 2)],
        ));
        // MTP and its DockChannel, at the offsets of the M5, behind the mapper of dart-disp0.
        let mtp_props = vec![
            ("compatible", strs(&["iop,ascwrap-v6"])),
            ("reg", u64s(&[0x7460_0000, 0x88000])),
            ("iommu-parent", u32v(0x53)),
        ];
        let offs = [0u64, 0x14000, 0x30000, 0x34000, 0x28000, 0x2c000];
        let reg: Vec<u64> = offs.iter().flat_map(|o| [0x74b0_0000 + o, 0x1000]).collect();
        let transport = node("mtp-transport", vec![("iommu-parent", u32v(0x53))], vec![]);
        let dc = vec![
            ("compatible", strs(&["dockchannel,t8002"])),
            ("reg", u64s(&reg)),
            ("fifo-size", u32v(0x800)),
        ];
        let io = at(&mut t, &["arm-io"]);
        io.children.push(node("mtp", mtp_props, vec![]));
        io.children.push(node("dockchannel-mtp", dc, vec![transport]));
        let wdt = vec![
            ("compatible", strs(&["wdt,t8142", "wdt,s5l8960x"])),
            ("reg", u64s(&[0x782b_0000, 0x4000, 0x782b_c230, 4])),
        ];
        io.children.push(node("wdt", wdt, vec![]));
        bytes(&t)
    })
}
