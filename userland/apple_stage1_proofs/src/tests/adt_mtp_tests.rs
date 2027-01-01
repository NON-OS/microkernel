// NONOS Operating System (AGPL-3.0-or-later)
//! MTP and its DockChannel, read from an ADT laid out as the M5 and
//! written into the tree of the kernel: the mailbox 0x8000 into the window of MTP,
//! the DockChannel config and data at their offsets, the size of the FIFO,
//! and both behind the DART of MTP, as the finder of the kernel reads them back. A DockChannel
//! of another layout, MTP and its transport naming different mappers, or a
//! mapper on no DART the stage kept, and nothing of MTP is written.

use super::adt_dart_tests::{adt_with, dart_named, mapper};
use crate::adt::Adt;
use crate::adt_dart::PHANDLE_BASE;
use crate::adt_mtp::{find, Mtp, MtpError};
use crate::arch::fdt::find::iommus::{iommus as kernel_iommus, Iommus};
use crate::arch::fdt::find::mtp::{find as kernel_mtp, MtpInfo};
use crate::arch::fdt::parser::Fdt;
use crate::fixture::*;
use crate::kernel_tree;
use crate::machine;

use super::kernel_tree_tests::PLAN;
/// Where arm-io child address 0 lands in the fixture.
const IO: u64 = 0x2_1000_0000;
pub(super) const OFFSETS: [u64; 6] = [0, 0x14000, 0x30000, 0x34000, 0x28000, 0x2c000];

pub(super) fn nodes(offsets: [u64; 6], transport_parent: u32) -> Vec<N> {
    let mtp = node(
        "mtp",
        vec![
            ("compatible", strs(&["iop,ascwrap-v6"])),
            ("reg", u64s(&[0x7460_0000, 0x88000])),
            ("iommu-parent", u32v(0xef)),
        ],
        vec![],
    );
    let reg: Vec<u64> = offsets.iter().flat_map(|o| [0x74b0_0000 + o, 0x1000]).collect();
    let transport = node("mtp-transport", vec![("iommu-parent", u32v(transport_parent))], vec![]);
    let dc = node(
        "dockchannel-mtp",
        vec![
            ("compatible", strs(&["dockchannel,t8002"])),
            ("reg", u64s(&reg)),
            ("fifo-size", u32v(0x800)),
        ],
        vec![transport],
    );
    let dart = dart_named(
        "dart-mtp",
        0x7480_0000,
        2,
        Some(&[b"DART", b"DAPF"]),
        vec![mapper("mapper-mtp", 0xef, 0)],
    );
    vec![mtp, dc, dart]
}

#[test]
fn mtp_is_read_as_the_m5_lays_it_out_and_written_behind_its_dart() {
    let blob = adt_with(nodes(OFFSETS, 0xef));
    let adt = Adt::new(&blob).unwrap();
    let want = Mtp {
        asc: (IO + 0x7460_0000, 0x88000),
        mailbox: (IO + 0x7460_8000, 0x4000),
        config: (IO + 0x74b3_0000, 0x1000),
        data: (IO + 0x74b3_4000, 0x1000),
        fifo: 0x800,
        iommu_parent: 0xef,
    };
    assert_eq!(find(&adt), Some(Ok(want)));
    let m = machine::read(&adt).unwrap();
    let (mut out, mut strings) = (vec![0u8; 16384], vec![0u8; 1024]);
    let len = kernel_tree::write(&m, &PLAN, &mut out, &mut strings).unwrap();
    let fdt = Fdt::from_bytes(&out[..len]).unwrap();
    let named = |prefix: &[u8]| {
        fdt.nodes().flatten().find(|n| n.name.starts_with(prefix)).expect("written")
    };
    for prefix in [&b"mailbox@"[..], b"input@"] {
        let n = named(prefix);
        let Iommus::Streams { entries, count } = kernel_iommus(&fdt, &n).unwrap() else {
            panic!("no iommus")
        };
        assert_eq!((entries[0], count), ((PHANDLE_BASE, 0), 1), "behind MTP's DART");
    }
    let got = kernel_mtp(&fdt).unwrap();
    let want_k = MtpInfo {
        asc: Some(want.asc),
        mailbox: want.mailbox,
        config: want.config,
        data: want.data,
        fifo: 0x800,
        dart: PHANDLE_BASE,
        stream: 0,
    };
    assert_eq!(got, Some(want_k), "the kernel reads back what the stage wrote");
    let input = named(b"input@");
    assert_eq!(fdt.mmio(&input, 1).unwrap().map(|w| w.0), Some(IO + 0x74b3_4000), "data");
}

#[test]
fn another_layout_other_mappers_or_no_dart_write_nothing_of_mtp() {
    let mut shifted = OFFSETS;
    shifted[2] = 0x20000;
    let adt_of = |v: Vec<N>| adt_with(v);
    assert_eq!(
        find(&Adt::new(&adt_of(nodes(shifted, 0xef))).unwrap()),
        Some(Err(MtpError::Layout))
    );
    assert_eq!(find(&Adt::new(&adt_of(nodes(OFFSETS, 0xee))).unwrap()), Some(Err(MtpError::Iommu)));
    let mut no_dart = nodes(OFFSETS, 0xef);
    no_dart.pop();
    let blob = adt_of(no_dart);
    let m = machine::read(&Adt::new(&blob).unwrap()).unwrap();
    assert!(matches!(m.mtp, Some(Ok(_))));
    let (mut out, mut strings) = (vec![0u8; 16384], vec![0u8; 1024]);
    let len = kernel_tree::write(&m, &PLAN, &mut out, &mut strings).unwrap();
    let fdt = Fdt::from_bytes(&out[..len]).unwrap();
    assert!(fdt
        .nodes()
        .flatten()
        .all(|n| !n.name.starts_with(b"input@") && !n.name.starts_with(b"mailbox@")));
    assert_eq!(kernel_mtp(&fdt), Ok(None), "no MTP for the kernel");
}
