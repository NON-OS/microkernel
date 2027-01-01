// NONOS Operating System (AGPL-3.0-or-later)
//! The range of device addresses the DART of MTP is meant for: read from the
//! node that holds the mapper of MTP, in four or eight bytes, and read back
//! by the kernel; one out of form is none, and MTP is described all the same.

use super::adt_dart_tests::{adt_with, two};
use super::adt_mtp_tests::{nodes, OFFSETS};
use super::kernel_tree_tests::PLAN;
use crate::adt::Adt;
use crate::adt_mtp_range::find;
use crate::arch::fdt::find::mtp::{find as mtp, range};
use crate::arch::fdt::parser::Fdt;
use crate::fixture::*;
use crate::{kernel_tree, machine};

const BASE: u64 = 0x100_0000_4000;
const LEN: u64 = 0xffff_0000;

/// The range the stage reads from a DART of MTP with these two properties, and
/// that the kernel reads the same one.
fn read(base: &[u8], len: Option<&[u8]>) -> Option<(u64, u64)> {
    let mut all = nodes(OFFSETS, 0xef);
    let dart = all.last_mut().expect("the DART");
    dart.props.retain(|p| p.0 != "vm-base");
    dart.props.push(("vm-base", base.to_vec()));
    dart.props.extend(len.map(|l| ("vm-size", l.to_vec())));
    all.insert(0, two().remove(0));
    let blob = adt_with(all);
    let adt = Adt::new(&blob).unwrap();
    let m = machine::read(&adt).unwrap();
    let (mut out, mut strings) = (vec![0u8; 16384], vec![0u8; 1024]);
    let n = kernel_tree::write(&m, &PLAN, &mut out, &mut strings).unwrap();
    let fdt = Fdt::from_bytes(&out[..n]).unwrap();
    assert!(mtp(&fdt).unwrap().is_some(), "MTP is described whatever its range");
    assert_eq!((m.mtp_range, range(&fdt)), (find(&adt, 0xef), find(&adt, 0xef)));
    assert_eq!(find(&adt, 0xee), None, "no DART holds that mapper");
    m.mtp_range
}

#[test]
fn the_range_is_that_of_the_dart_of_mtp_in_either_width() {
    assert_eq!(read(&u64s(&[BASE]), Some(&u64s(&[LEN]))), Some((BASE, LEN)));
    assert_eq!(read(&u32v(0x4000), Some(&u32v(0xffff_0000))), Some((0x4000, LEN)));
}

#[test]
fn a_range_out_of_form_is_none() {
    assert_eq!(read(&u64s(&[BASE]), None), None);
    for len in [&u64s(&[0])[..], &[1, 2, 3], &[], &u64s(&[u64::MAX])] {
        assert_eq!(read(&u64s(&[BASE]), Some(len)), None, "{len:x?}");
    }
}
