// NONOS Operating System (AGPL-3.0-or-later)
//! The edges of the windows of a DART node: a `reg` that holds no whole
//! number of them, or one window of any kind that does not translate, leaves
//! the DART out; the least window and the most windows are taken.

use super::adt_dart_tests::{adt_with, dart, dart_named, mapper};
use crate::adt::{Adt, AdtError};
use crate::adt_dart::{find, Dart, DartError, WINDOW_MIN};
use crate::fixture::{at, bytes, m5_tree, set, u32v, u64s, N};

const AT: u64 = 0x0_7500_0000;
const BAD: Option<DartError> = Some(DartError::Adt(AdtError::BadValue));

/// How many DARTs the tree gives, and why the first one left out was.
fn read(tree: &N) -> (usize, Option<DartError>) {
    let blob = bytes(tree);
    let d = find(&Adt::new(&blob).unwrap()).unwrap();
    (d.count, d.refused.map(|r| r.why))
}

#[test]
fn a_reg_of_no_whole_number_of_windows_leaves_its_dart_out() {
    let whole = u64s(&[AT, 0x4000]);
    for reg in [vec![], whole[..12].to_vec(), [&whole[..], &[0; 4]].concat()] {
        let mut odd = dart("dart-x", AT, 1, vec![mapper("m", 0x60, 1)]);
        let len = reg.len();
        set(&mut odd, "reg", reg);
        let mut t = m5_tree();
        at(&mut t, &["arm-io"]).children.push(odd);
        assert_eq!(read(&t), (0, BAD), "{len} bytes");
    }
}

#[test]
fn a_bus_whose_addresses_have_no_cells_describes_no_dart() {
    for reg in [vec![], u64s(&[AT, 0x4000])] {
        let mut t = m5_tree();
        let bus = at(&mut t, &["arm-io"]);
        let mut odd = dart("dart-x", AT, 1, vec![]);
        set(&mut odd, "reg", reg);
        bus.children.push(odd);
        set(bus, "#address-cells", u32v(0));
        set(bus, "#size-cells", u32v(0));
        assert_eq!(read(&t), (0, BAD));
    }
}

#[test]
fn a_filter_window_outside_the_bus_leaves_its_dart_out() {
    let mut mtp = dart_named("dart-mtp", AT, 2, Some(&[b"DART", b"DAPF"]), vec![]);
    set(&mut mtp, "reg", u64s(&[AT, 0x4000, 0x5_0000_0000, 0x4000]));
    let d = find(&Adt::new(&adt_with(vec![mtp])).unwrap()).unwrap();
    let why = DartError::Adt(AdtError::Untranslatable);
    assert_eq!((d.count, d.refused.map(|r| r.why)), (0, Some(why)));
}

#[test]
fn the_least_window_and_the_most_windows_are_taken() {
    let mut least = dart("dart-x", AT, 1, vec![]);
    set(&mut least, "reg", u64s(&[AT, WINDOW_MIN]));
    let d = find(&Adt::new(&adt_with(vec![least])).unwrap()).unwrap();
    assert_eq!(d.units[0], Some(Dart { base: 0x2_8500_0000, size: WINDOW_MIN }));

    let many = |n: usize| {
        let mut kinds = vec![b"PSWR"; n];
        kinds[n - 1] = b"DART";
        adt_with(vec![dart_named("dart-x", AT, n, Some(&kinds), vec![])])
    };
    let d = find(&Adt::new(&many(32)).unwrap()).unwrap();
    assert_eq!(d.units[0], Some(Dart { base: 0x2_8500_0000 + 31 * 0x4000, size: 0x4000 }));
    let d = find(&Adt::new(&many(33)).unwrap()).unwrap();
    assert_eq!((d.count, d.refused.map(|r| r.why)), (0, Some(DartError::Instance)));
}
