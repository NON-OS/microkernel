// NONOS Operating System (AGPL-3.0-or-later)
//! An MTP the stage does not hand over is told to the kernel with its reason,
//! one handed over or not in the ADT is not.

use super::adt_dart_tests::adt_with;
use super::adt_mtp_tests::{nodes, OFFSETS};
use super::kernel_tree_tests::PLAN;
use crate::adt::Adt;
use crate::arch::fdt::find::mtp::find as mtp;
use crate::arch::fdt::find::mtp_left_out::{find, LeftOut};
use crate::arch::fdt::parser::Fdt;
use crate::fixture::*;
use crate::{kernel_tree, machine};

/// Whether the kernel finds MTP, and why not as the stage tells it.
fn told(nodes: Vec<N>) -> (bool, Option<LeftOut>) {
    let blob = adt_with(nodes);
    let m = machine::read(&Adt::new(&blob).unwrap()).unwrap();
    let (mut out, mut strings) = (vec![0u8; 16384], vec![0u8; 1024]);
    let n = kernel_tree::write(&m, &PLAN, &mut out, &mut strings).unwrap();
    let fdt = Fdt::from_bytes(&out[..n]).unwrap();
    (mtp(&fdt).unwrap().is_some(), find(&fdt))
}

#[test]
fn an_mtp_left_out_is_told_with_its_reason() {
    assert_eq!(told(nodes(OFFSETS, 0xef)), (true, None));
    assert_eq!(told(nodes(OFFSETS, 0xee)), (false, Some(LeftOut::Unread)), "two mappers");
    let mut no_dart = nodes(OFFSETS, 0xef);
    no_dart.pop();
    assert_eq!(told(no_dart), (false, Some(LeftOut::NoDart)));
    assert_eq!(told(vec![]), (false, None), "a machine without one");
}
