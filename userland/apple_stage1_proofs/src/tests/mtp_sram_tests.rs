// NONOS Operating System (AGPL-3.0-or-later)
//! The SRAM of MTP is in the tree where its ASC lies as on the M5, and
//! nowhere else; MTP is described the same either way.

use super::adt_dart_tests::adt_with;
use super::adt_mtp_tests::{nodes, OFFSETS};
use super::kernel_tree_tests::PLAN;
use crate::adt::Adt;
use crate::arch::fdt::find::{mtp::find, mtp_sram::sram};
use crate::arch::fdt::parser::Fdt;
use crate::fixture::*;
use crate::{kernel_tree, machine};

type Window = Option<(u64, u64)>;

/// The ASC the kernel finds with that of the ADT at `at` in arm-io, and the
/// SRAM.
fn with_asc(at: u64) -> (Window, Window) {
    let mut all = nodes(OFFSETS, 0xef);
    all[0].props.retain(|p| p.0 != "reg");
    all[0].props.push(("reg", u64s(&[at, 0x88000, 0x1_8405_0000, 0x4000])));
    let blob = adt_with(all);
    let m = machine::read(&Adt::new(&blob).unwrap()).unwrap();
    let (mut out, mut strings) = (vec![0u8; 16384], vec![0u8; 1024]);
    let len = kernel_tree::write(&m, &PLAN, &mut out, &mut strings).unwrap();
    let fdt = Fdt::from_bytes(&out[..len]).unwrap();
    (find(&fdt).unwrap().expect("MTP").asc, sram(&fdt))
}

#[test]
fn the_sram_is_told_for_the_asc_of_the_m5_alone() {
    let m5 = (Some((0x3_9460_0000, 0x88000)), Some((0x3_946c_0000, 0x10_0000)));
    assert_eq!(with_asc(0x1_8460_0000), m5);
    assert_eq!(with_asc(0x1_84a0_0000), (Some((0x3_94a0_0000, 0x88000)), None));
}
