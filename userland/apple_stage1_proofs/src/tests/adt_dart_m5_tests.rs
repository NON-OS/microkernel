// NONOS Operating System (AGPL-3.0-or-later)
//! Every DART node of an M5 (t8142), with the windows and arm-io `ranges` its
//! device tree gives: the stage keeps all 36 DART windows, and the kernel
//! reads the same 36 back from the tree the stage writes.

use crate::adt::Adt;
use crate::adt_dart::{find, PHANDLE_BASE};
use crate::arch::fdt::{find::dart as kernel_dart, parser::Fdt};
use crate::fixture::{at, bytes, m5_tree, node, set, strs, u32v, u64s};
use crate::{kernel_tree, machine};

/// A node: its name, then each window as (is a DART, child address, length).
type Row = (&'static str, &'static [(bool, u64, u64)]);

/// The two windows that end every node, neither of them a DART.
const TAIL: [(bool, u64, u64); 2] =
    [(false, 0x1_7071_4000, 0x4000), (false, 0x1_7829_8000, 0x4000)];

#[rustfmt::skip]
const NODES: [Row; 29] = [
    ("dart-apcie0", &[(true, 0x2_7800_0000, 0x2_0000)]),
    ("dart-apciec0", &[(true, 0x1_f400_0000, 0xc000)]),
    ("dart-acio0", &[(true, 0x4_01a8_0000, 0xc000)]),
    ("dart-apciec1", &[(true, 0x1_fc00_0000, 0xc000)]),
    ("dart-acio1", &[(true, 0x4_09a8_0000, 0xc000)]),
    ("dart-aop", &[(true, 0x1_80fc_0000, 0xc000)]),
    ("dart-pmp", &[(true, 0x1_7030_0000, 0xc000)]),
    ("dart-sep", &[(true, 0xf8b8_0000, 0x2_0000)]),
    ("dart-sio", &[(true, 0x1_9506_0000, 0x2_0000)]),
    ("dart-mtp", &[(true, 0x1_8480_0000, 0xc000), (false, 0x1_8481_0000, 0x4000)]),
    ("dart-usb0", &[(true, 0x4_02f0_0000, 0xc000), (true, 0x4_02f8_0000, 0xc000)]),
    ("dart-usb1", &[(true, 0x4_0af0_0000, 0xc000), (true, 0x4_0af8_0000, 0xc000)]),
    ("dart-dcp", &[(true, 0x7634_0000, 0x2_0000)]),
    ("dart-disp0", &[(true, 0x7630_0000, 0xc000), (false, 0x7631_4000, 0x4000)]),
    ("dart-disp0-isoc", &[(true, 0x7618_0000, 0x2_0000)]),
    ("dart-dcpext0", &[(true, 0x2_f634_0000, 0x2_0000)]),
    ("dart-dispext0", &[(true, 0x2_f630_0000, 0xc000), (false, 0x2_f631_4000, 0x4000)]),
    ("dart-dispext0-isoc", &[(true, 0x2_f618_0000, 0x2_0000)]),
    ("dart-dcpext1", &[(true, 0x1_9a34_0000, 0x2_0000)]),
    ("dart-dispext1", &[(true, 0x1_9a30_0000, 0xc000), (false, 0x1_9a31_4000, 0x4000)]),
    ("dart-dispext1-isoc", &[(true, 0x1_9a18_0000, 0x2_0000)]),
    ("dart-scaler", &[(true, 0xf526_0000, 0x2_0000)]),
    ("dart-jpeg", &[(true, 0xf102_0000, 0xc000)]),
    ("dart-ave", &[(true, 0x7108_0000, 0xc000), (true, 0x710a_0000, 0xc000), (false, 0x7109_4000, 0x4000), (false, 0x710b_0000, 0x4000)]),
    ("dart-avd", &[(true, 0x2_f102_0000, 0x2_0000)]),
    ("dart-apr", &[(true, 0x1_9102_0000, 0xc000), (false, 0x1_9103_4000, 0x4000)]),
    ("dart-scdc", &[(true, 0x1_9104_0000, 0x2_0000)]),
    ("dart-isp", &[(true, 0x2_928c_0000, 0xc000), (true, 0x2_928e_0000, 0xc000), (true, 0x2_9290_0000, 0xc000), (false, 0x2_928f_4000, 0x4000), (false, 0x2_9291_4000, 0x4000), (false, 0x2_928d_0000, 0x4000)]),
    ("dart-ane", &[(true, 0x2_1180_0000, 0xc000), (true, 0x2_1182_0000, 0xc000), (true, 0x2_1184_0000, 0xc000), (false, 0x2_1181_0000, 0x4000)]),
];

/// Where the DART windows are for the CPU, in tree order.
#[rustfmt::skip]
const WANT: [(u64, u64); 36] = [
    (0x4_8800_0000, 0x2_0000), (0x4_0400_0000, 0xc000), (0x4_01a8_0000, 0xc000),
    (0x4_0c00_0000, 0xc000), (0x4_09a8_0000, 0xc000), (0x3_90fc_0000, 0xc000),
    (0x3_8030_0000, 0xc000), (0x3_08b8_0000, 0x2_0000), (0x3_a506_0000, 0x2_0000),
    (0x3_9480_0000, 0xc000), (0x4_02f0_0000, 0xc000), (0x4_02f8_0000, 0xc000),
    (0x4_0af0_0000, 0xc000), (0x4_0af8_0000, 0xc000), (0x2_8634_0000, 0x2_0000),
    (0x2_8630_0000, 0xc000), (0x2_8618_0000, 0x2_0000), (0x5_0634_0000, 0x2_0000),
    (0x5_0630_0000, 0xc000), (0x5_0618_0000, 0x2_0000), (0x3_aa34_0000, 0x2_0000),
    (0x3_aa30_0000, 0xc000), (0x3_aa18_0000, 0x2_0000), (0x3_0526_0000, 0x2_0000),
    (0x3_0102_0000, 0xc000), (0x2_8108_0000, 0xc000), (0x2_810a_0000, 0xc000),
    (0x5_0102_0000, 0x2_0000), (0x3_a102_0000, 0xc000), (0x3_a104_0000, 0x2_0000),
    (0x4_a28c_0000, 0xc000), (0x4_a28e_0000, 0xc000), (0x4_a290_0000, 0xc000),
    (0x4_2180_0000, 0xc000), (0x4_2182_0000, 0xc000), (0x4_2184_0000, 0xc000),
];

/// arm-io `ranges`: child, parent, length.
#[rustfmt::skip]
pub(super) const RANGES: [u64; 66] = [
    0x0, 0x2_1000_0000, 0x3_f000_0000,
    0x4_0000_0000, 0x4_0000_0000, 0x407_4000,
    0x4_0800_0000, 0x4_0800_0000, 0x407_4000,
    0x4_1000_0000, 0x4_1000_0000, 0x407_4000,
    0x4_1800_0000, 0x4_1800_0000, 0x407_4000,
    0x8_0000_0000, 0x8_0000_0000, 0x2_0000_0000,
    0xc_0000_0000, 0xc_0000_0000, 0x2_0000_0000,
    0x10_0000_0000, 0x10_0000_0000, 0x2_0000_0000,
    0x14_0000_0000, 0x14_0000_0000, 0x2_0000_0000,
    0xa_0000_0000, 0xa_0000_0000, 0x8000_0000,
    0xe_0000_0000, 0xe_0000_0000, 0x8000_0000,
    0x12_0000_0000, 0x12_0000_0000, 0x8000_0000,
    0x16_0000_0000, 0x16_0000_0000, 0x8000_0000,
    0x1c_5000_0000, 0x1c_5000_0000, 0x1000_0000,
    0x1c_6000_0000, 0x1c_6000_0000, 0x1000_0000,
    0x1c_7000_0000, 0x1c_7000_0000, 0x1000_0000,
    0x1c_8000_0000, 0x1c_8000_0000, 0x1000_0000,
    0x1c_b000_0000, 0x1c_b000_0000, 0x1000_0000,
    0xb_c000_0000, 0xb_c000_0000, 0x2000_0000,
    0xb_8000_0000, 0xb_8000_0000, 0x4000_0000,
    0xa_c000_0000, 0xa_c000_0000, 0x2000_0000,
    0xa_8000_0000, 0xa_8000_0000, 0x4000_0000,
];

fn m5_darts() -> Vec<u8> {
    let mut tree = m5_tree();
    let io = at(&mut tree, &["arm-io"]);
    set(io, "ranges", u64s(&RANGES));
    io.children.extend(NODES.iter().map(|(name, own)| {
        let (mut reg, mut instance) = (Vec::new(), Vec::new());
        for (is_dart, base, len) in own.iter().chain(&TAIL) {
            reg.extend([*base, *len]);
            instance.extend(if *is_dart { *b"TRAD" } else { *b"RWSP" });
            instance.extend([0; 12]);
        }
        let props = vec![
            ("compatible", strs(&["dart,t8110"])),
            ("reg", u64s(&reg)),
            ("instance", instance),
            ("page-size", u32v(0x4000)),
        ];
        node(name, props, vec![])
    }));
    bytes(&tree)
}

#[test]
fn the_stage_keeps_every_dart_window_of_an_m5() {
    let blob = m5_darts();
    let darts = find(&Adt::new(&blob).unwrap()).unwrap();
    let got: Vec<_> =
        darts.units[..darts.count].iter().flatten().map(|d| (d.base, d.size)).collect();
    assert_eq!(got, WANT);
}

/// What iBoot hands over: three PCIe mappers without a stream, on the first
/// DART of the tree.
#[test]
fn the_pcie_mappers_of_an_m5_without_a_stream_cost_no_dart() {
    let mut tree = m5_tree();
    let io = at(&mut tree, &["arm-io"]);
    set(io, "ranges", u64s(&RANGES));
    let child = |name: &str, phandle: u32, stream: Option<u32>| {
        let mut props =
            vec![("compatible", strs(&["iommu-mapper"])), ("AAPL,phandle", u32v(phandle))];
        props.extend(stream.map(|s| ("reg", u32v(s))));
        node(name, props, vec![])
    };
    let dart = |name: &str, base: u64, mappers| {
        let props = vec![
            ("compatible", strs(&["dart,t8110"])),
            ("reg", u64s(&[base, 0x2_0000])),
            ("instance", [&b"TRAD"[..], &[0; 12]].concat()),
            ("vm-base", u64s(&[0])),
        ];
        node(name, props, mappers)
    };
    let pcie = vec![
        child("mapper-apcie0-control", 0x91, None),
        child("mapper-apcie0-alpha", 0x92, None),
        child("mapper-apcie0-beta", 0x93, None),
        child("mapper-apcie0-piodma", 0x94, Some(17)),
    ];
    io.children.push(dart("dart-apcie0", 0x2_7800_0000, pcie));
    io.children.push(dart("dart-mtp", 0x1_8480_0000, vec![child("mapper-mtp", 0x95, Some(0))]));
    let d = find(&Adt::new(&bytes(&tree)).unwrap()).unwrap();
    assert_eq!((d.count, d.live_mappers(), d.left_out), (2, 2, 0));
    assert_eq!([0x91, 0x92, 0x93].map(|p| d.resolve(p)), [None; 3]);
    assert_eq!((d.resolve(0x94), d.resolve(0x95)), (Some((0, 17)), Some((1, 0))));
}

#[test]
fn the_kernel_reads_every_dart_window_of_an_m5_back() {
    let blob = m5_darts();
    let m = machine::read(&Adt::new(&blob).unwrap()).unwrap();
    let (mut out, mut strings) = (vec![0u8; 16384], vec![0u8; 1024]);
    let len =
        kernel_tree::write(&m, &super::kernel_tree_tests::PLAN, &mut out, &mut strings).unwrap();
    let fdt = Fdt::from_bytes(&out[..len]).unwrap();
    let got: Vec<_> = kernel_dart::find(&fdt).unwrap().iter().copied().collect();
    let want: Vec<_> = WANT
        .iter()
        .zip(PHANDLE_BASE..)
        .map(|(&(base, size), phandle)| kernel_dart::DartInfo { base, size, phandle })
        .collect();
    assert_eq!(got, want);
}
