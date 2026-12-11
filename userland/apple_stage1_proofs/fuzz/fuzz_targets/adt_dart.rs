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

//! An M5-shaped ADT with two DARTs, damaged by the byte edits of the input, or
//! the input itself: the ADT, the machine and its DARTs are read without a
//! panic; every mapper kept is on a kept DART, below its 256 streams, with
//! a phandle no other mapper has; and the tree of the kernel written from the
//! machine reads back, by the finder of the kernel, as exactly the windows
//! the stage kept, each with the phandle the stage gave it; every kept
//! the phandle of mapper resolves to the `iommus` of its own DART and stream;
//! MTP is written only when read whole and behind a DART kept; and the
//! watchdog kept holds its registers and reads back as written.

#![no_main]

use std::sync::OnceLock;

use apple_stage1_proofs::adt::Adt;
use apple_stage1_proofs::adt_dart::{PHANDLE_BASE, STREAMS};
use apple_stage1_proofs::arch::fdt::find::dart as kernel_dart;
use apple_stage1_proofs::arch::fdt::find::wdt as kernel_wdt;
use apple_stage1_proofs::arch::fdt::parser::Fdt;
use apple_stage1_proofs::fixture::*;
use apple_stage1_proofs::kernel_tree::{self, Plan};
use apple_stage1_proofs::kernel_tree_dart::iommus;
use apple_stage1_proofs::machine;
use libfuzzer_sys::fuzz_target;

const PLAN: Plan = Plan { reserved: (0x100_0000_0000, 0x40_0000), spin_table: 0x100_0010_0000 };

fn seed() -> &'static [u8] {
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

fuzz_target!(|data: &[u8]| {
    let Some((&mode, edits)) = data.split_first() else { return };
    let blob = if mode & 1 == 0 {
        let mut b = seed().to_vec();
        for e in edits.chunks_exact(3) {
            let at = usize::from(u16::from_le_bytes([e[0], e[1]])) % b.len();
            b[at] = e[2];
        }
        b
    } else {
        edits.to_vec()
    };
    let Ok(adt) = Adt::new(&blob) else { return };
    let Ok(m) = machine::read(&adt) else { return };
    let Ok(darts) = &m.darts else { return };
    for (i, mp) in darts.mappers[..darts.mapper_count].iter().flatten().enumerate() {
        assert!(mp.dart < darts.count && u32::from(mp.stream) < STREAMS && mp.phandle != 0);
        let earlier = darts.mappers[..i].iter().flatten();
        assert!(earlier.clone().all(|e| e.phandle != mp.phandle), "a mapper phandle twice");
        let want = [PHANDLE_BASE + mp.dart as u32, u32::from(mp.stream)];
        assert_eq!(iommus(&m.darts, mp.phandle), Some(want), "a mapper resolves to its DART");
    }
    let (mut out, mut strings) = (vec![0u8; 65536], vec![0u8; 4096]);
    let Ok(len) = kernel_tree::write(&m, &PLAN, &mut out, &mut strings) else { return };
    let fdt = Fdt::from_bytes(&out[..len]).expect("the stage's own tree parses");
    // The watchdog the stage keeps holds its registers and is read back
    // by the finder of the kernel as it was written.
    if let Some((base, size)) = m.wdt {
        assert!(size >= 0x20 && base.checked_add(size).is_some());
    }
    assert_eq!(kernel_wdt::find(&fdt).ok().flatten(), m.wdt, "the watchdog read back");
    // MTP is written only behind a DART the stage kept, its FIFO in range.
    let written = fdt.nodes().flatten().any(|n| n.name.starts_with(b"input@"));
    match &m.mtp {
        Some(Ok(mtp)) => {
            assert!(mtp.fifo > 0 && mtp.fifo <= 0x1_0000);
            assert_eq!(written, iommus(&m.darts, mtp.iommu_parent).is_some());
        }
        _ => assert!(!written, "MTP written though not read"),
    }
    let k = kernel_dart::find(&fdt).expect("the kernel takes every DART the stage kept");
    let kept: Vec<(u64, u64)> =
        darts.units[..darts.count].iter().flatten().map(|d| (d.base, d.size)).collect();
    let got: Vec<(u64, u64)> = k.iter().map(|d| (d.base, d.size)).collect();
    assert_eq!(got, kept);
    assert!(k.iter().enumerate().all(|(i, d)| d.phandle == PHANDLE_BASE + i as u32));
});
