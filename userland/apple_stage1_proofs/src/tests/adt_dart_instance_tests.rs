// NONOS Operating System (AGPL-3.0-or-later)
//! A DART node windows as its `instance` names them, in the shapes the
//! The ADT of M5 has: the one DART window is used whatever its neighbours
//! (`DAPF`, `SMMU`, `PSWR`), so MTP DART and mapper are kept; a node of
//! several DART windows has each described and no mapper taken; an `instance` not 16
//! bytes a window, or naming no DART, leaves that DART out.

use super::adt_dart_tests::{adt_with, dart, dart_named, mapper};
use crate::adt::Adt;
use crate::adt_dart::PHANDLE_BASE;
use crate::adt_dart::{find, Dart, DartError};
use crate::kernel_tree_dart::iommus;

const DART: &[u8; 4] = b"DART";

#[test]
fn the_dart_window_is_used_beside_a_dapf_and_power_windows() {
    let mtp = dart_named(
        "dart-mtp",
        0x0_7480_0000,
        4,
        Some(&[DART, b"DAPF", b"PSWR", b"PSWR"]),
        vec![mapper("mapper-mtp", 0xef, 0)],
    );
    let disp = dart_named(
        "dart-disp0",
        0x0_7500_0000,
        4,
        Some(&[b"PSWR", DART, b"SMMU", b"PSWR"]),
        vec![],
    );
    let d = find(&Adt::new(&adt_with(vec![mtp, disp])).unwrap()).unwrap();
    assert_eq!((d.count, d.left_out), (2, 0));
    assert_eq!(d.units[0], Some(Dart { base: 0x2_8480_0000, size: 0x4000 }), "window 0");
    assert_eq!(d.units[1], Some(Dart { base: 0x2_8500_4000, size: 0x4000 }), "the DART window, 1");
    assert_eq!(iommus(&Ok(d), 0xef), Some([PHANDLE_BASE, 0]), "MTP's devices can name it");
}

#[test]
fn several_dart_windows_are_each_described_and_no_mapper_taken() {
    let usb = dart_named(
        "dart-usb0",
        0x0_7480_0000,
        4,
        Some(&[b"DART", b"DART", b"PSWR", b"PSWR"]),
        vec![mapper("m", 0x60, 1)],
    );
    let d = find(&Adt::new(&adt_with(vec![usb])).unwrap()).unwrap();
    assert_eq!((d.count, d.left_out, d.resolve(0x60)), (2, 1, None));
    assert_eq!(d.units[0], Some(Dart { base: 0x2_8480_0000, size: 0x4000 }), "the LLT instance");
    assert_eq!(d.units[1], Some(Dart { base: 0x2_8480_4000, size: 0x4000 }), "the BLK instance");
}

#[test]
fn an_instance_read_wrongly_leaves_that_dart_out() {
    let good = || dart_named("dart-mtp", 0x0_7480_0000, 2, Some(&[DART, b"DAPF"]), vec![]);
    let none = dart_named("dart-x", 0x0_7500_0000, 2, Some(&[b"PSWR", b"DAPF"]), vec![]);
    let short = dart_named("dart-x", 0x0_7500_0000, 3, Some(&[DART, b"DAPF"]), vec![]);
    for bad in [none, short] {
        let d = find(&Adt::new(&adt_with(vec![good(), bad])).unwrap()).unwrap();
        assert_eq!((d.count, d.left_out), (1, 1));
        assert_eq!(d.refused.map(|r| r.why), Some(DartError::Instance));
    }
}

#[test]
fn a_window_whose_end_runs_past_the_address_space_leaves_its_dart_out() {
    use crate::fixture::{set, u64s};
    let mut far = dart_named("dart-x", 0x0_7500_0000, 1, None, vec![]);
    set(&mut far, "reg", u64s(&[0x0_7500_0000, u64::MAX - 0x1000]));
    let d = find(&Adt::new(&adt_with(vec![far])).unwrap()).unwrap();
    let why = d.refused.map(|r| r.why);
    assert!(matches!(why, Some(DartError::Window | DartError::Adt(_))), "{why:?}");
    assert_eq!((d.count, d.left_out), (0, 1));
}

#[test]
fn a_dart_is_read_at_its_own_window_whatever_its_name() {
    let named = |at, phandle| dart("dart-x", at, 1, vec![mapper("m", phandle, 2)]);
    let twins = vec![named(0x0_7480_0000, 0x60), named(0x0_7500_0000, 0x61)];
    let d = find(&Adt::new(&adt_with(twins)).unwrap()).unwrap();
    assert_eq!((d.resolve(0x60), d.resolve(0x61)), (Some((0, 2)), Some((1, 2))));
    assert_eq!(d.units[0], Some(Dart { base: 0x2_8480_0000, size: 0x4000 }));
    assert_eq!(d.units[1], Some(Dart { base: 0x2_8500_0000, size: 0x4000 }), "the second one");
    // A name that is a path to another node.
    let other = dart("aic/", 0x0_7500_0000, 1, vec![]);
    let d = find(&Adt::new(&adt_with(vec![other])).unwrap()).unwrap();
    assert_eq!(d.units[0], Some(Dart { base: 0x2_8500_0000, size: 0x4000 }), "not the AIC");
}

#[test]
fn a_bus_with_a_cell_count_of_another_size_describes_no_dart() {
    use crate::fixture::{at, bytes, m5_tree, set, u64s};
    let mut t = m5_tree();
    at(&mut t, &["arm-io"]).children.push(dart("dart-x", 0x0_7500_0000, 1, vec![]));
    set(at(&mut t, &["arm-io"]), "#size-cells", u64s(&[2]));
    let d = find(&Adt::new(&bytes(&t)).unwrap()).unwrap();
    assert_eq!((d.count, d.refused_count), (0, 1));
}
