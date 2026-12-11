// NONOS Operating System (AGPL-3.0-or-later)
//! The ADT DARTs and mappers, read as m1n1 reads them, then written into
//! the kernel tree and read back by the DART finder of the kernel: each
//! window carried through `ranges`, each mapper stream and phandle kept;
//! and a DART or mapper read wrongly leaves every DART out.

use crate::adt::{Adt, AdtError};
use crate::adt_dart::{find, Dart, DartError, PHANDLE_BASE};
use crate::arch::fdt::find::dart as kernel_dart;
use crate::arch::fdt::parser::Fdt;
use crate::fixture::*;
use crate::kernel_tree::{self, Plan};
use crate::machine;

const PLAN: Plan = Plan { reserved: (0x100_0000_0000, 0x40_0000), spin_table: 0x100_0010_0000 };

pub(crate) fn mapper(name: &str, phandle: u32, stream: u32) -> N {
    let props = vec![
        ("compatible", strs(&["iommu-mapper"])),
        ("AAPL,phandle", u32v(phandle)),
        ("reg", u32v(stream)),
    ];
    node(name, props, vec![])
}

/// A DART at child address `at`, one window of `windows` each 0x4000 long.
pub(crate) fn dart(name: &str, at: u64, windows: usize, mappers: Vec<N>) -> N {
    dart_named(name, at, windows, None, mappers)
}

/// As `dart`, with an `instance` naming each window by its fourcc.
pub(crate) fn dart_named(
    name: &str,
    at: u64,
    windows: usize,
    kinds: Option<&[&[u8; 4]]>,
    mappers: Vec<N>,
) -> N {
    let reg: Vec<u64> = (0..windows as u64).flat_map(|i| [at + i * 0x4000, 0x4000]).collect();
    let mut props =
        vec![("compatible", strs(&["dart,t8110"])), ("reg", u64s(&reg)), ("vm-base", u32v(0))];
    if let Some(kinds) = kinds {
        let mut inst = Vec::new();
        for k in kinds {
            inst.extend(k.iter().rev());
            inst.extend([0u8; 4]);
            inst.extend(k.iter());
            inst.extend([0u8; 4]);
        }
        props.push(("instance", inst));
    }
    node(name, props, mappers)
}

pub(crate) fn adt_with(darts: Vec<N>) -> Vec<u8> {
    let mut t = m5_tree();
    at(&mut t, &["arm-io"]).children.extend(darts);
    bytes(&t)
}

pub(crate) fn two() -> Vec<N> {
    vec![
        dart("dart-usb0", 0x0_8f00_0000, 1, vec![mapper("mapper-usb0", 0x50, 1)]),
        dart(
            "dart-mtp",
            0x0_7480_0000,
            1,
            vec![mapper("mapper-mtp", 0x51, 0), mapper("mapper-hid", 0x52, 5)],
        ),
    ]
}

#[test]
fn darts_and_mappers_are_read_through_ranges_and_resolved_by_phandle() {
    let blob = adt_with(two());
    let d = find(&Adt::new(&blob).unwrap()).unwrap();
    assert_eq!(d.count, 2);
    assert_eq!(
        d.units[0],
        Some(Dart { base: 0x2_9f00_0000, size: 0x4000 }),
        "child 0 is 0x2_1000_0000"
    );
    assert_eq!(d.units[1], Some(Dart { base: 0x2_8480_0000, size: 0x4000 }));
    assert_eq!(
        (d.resolve(0x50), d.resolve(0x52), d.resolve(0x53)),
        (Some((0, 1)), Some((1, 5)), None)
    );
    assert_eq!((d.mapper_count, d.left_out), (3, 0));
}

#[test]
fn the_kernel_reads_back_exactly_the_darts_the_stage_wrote() {
    let blob = adt_with(two());
    let m = machine::read(&Adt::new(&blob).unwrap()).unwrap();
    let (mut out, mut strings) = (vec![0u8; 16384], vec![0u8; 1024]);
    let len = kernel_tree::write(&m, &PLAN, &mut out, &mut strings).unwrap();
    let fdt = Fdt::from_bytes(&out[..len]).unwrap();
    let got: Vec<_> = kernel_dart::find(&fdt).unwrap().iter().copied().collect();
    let want = [
        kernel_dart::DartInfo { base: 0x2_9f00_0000, size: 0x4000, phandle: PHANDLE_BASE },
        kernel_dart::DartInfo { base: 0x2_8480_0000, size: 0x4000, phandle: PHANDLE_BASE + 1 },
    ];
    assert_eq!(got, want);
}

#[test]
fn a_dart_of_several_windows_is_left_out_with_its_mappers() {
    let blob = adt_with(vec![dart("dart-acio0", 0x0_8000_0000, 2, vec![mapper("m", 0x60, 2)])]);
    let d = find(&Adt::new(&blob).unwrap()).unwrap();
    assert_eq!((d.count, d.left_out, d.mapper_count, d.resolve(0x60)), (0, 1, 0, None));
}

#[test]
fn a_dart_or_mapper_read_wrongly_leaves_every_dart_out() {
    let good = || dart("dart-usb0", 0x0_8f00_0000, 1, vec![mapper("mapper-usb0", 0x50, 1)]);
    let mut odd_vm = dart("dart-x", 0x0_9000_0000, 1, vec![]);
    set(&mut odd_vm, "vm-base", vec![0; 3]);
    let outside = dart("dart-far", 0x5_0000_0000, 1, vec![]);
    let mut small = dart("dart-s", 0x0_9000_0000, 1, vec![]);
    set(&mut small, "reg", u64s(&[0x0_9000_0000, 0x17ff]));
    let cases: [(N, DartError); 6] = [
        (small, DartError::Window),
        (odd_vm, DartError::VmBase),
        (outside, DartError::Adt(AdtError::Untranslatable)),
        (dart("dart-y", 0x0_9000_0000, 1, vec![mapper("m", 0x70, 256)]), DartError::Mapper),
        (dart("dart-y", 0x0_9000_0000, 1, vec![mapper("m", 0x50, 3)]), DartError::Mapper),
        (dart("dart-y", 0x0_9000_0000, 1, vec![mapper("m", 0, 3)]), DartError::Mapper),
    ];
    for (bad, why) in cases {
        let blob = adt_with(vec![good(), bad]);
        assert_eq!(find(&Adt::new(&blob).unwrap()).err(), Some(why));
        let m = machine::read(&Adt::new(&blob).unwrap()).unwrap();
        assert!(m.darts.is_err(), "the machine is still read, with no DART");
    }
}
