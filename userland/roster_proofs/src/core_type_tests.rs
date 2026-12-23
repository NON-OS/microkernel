// NONOS Operating System (AGPL-3.0-or-later)
//! The type of an Apple core from its affinity, and the machines whose
//! affinities say nothing of it.

use crate::arch::aarch64::apple::core_type::{core_type, CoreType};

const APPLE: u8 = 0x61;
const MIXED: [u64; 4] = [0x0, 0x5, 0x4_0100, 0x1_0200];

fn of(implementer: u8, own: u64, cores: &[u64]) -> Option<CoreType> {
    core_type(implementer, own, cores.iter().copied())
}

#[test]
fn the_bits_name_the_type() {
    assert_eq!(of(APPLE, 0x5, &MIXED), Some(CoreType::Efficiency));
    assert_eq!(of(APPLE, 0x4_0100, &MIXED), Some(CoreType::Middle));
    assert_eq!(of(APPLE, 0x1_0200, &MIXED), Some(CoreType::Performance));
    // The cluster alone says nothing: a second one of the same type.
    assert_eq!(of(APPLE, 0x100, &[0x0, 0x100, 0x1_0200]), Some(CoreType::Efficiency));
}

#[test]
fn cores_that_are_all_alike_have_no_type() {
    assert_eq!(of(APPLE, 0x1, &[0x0, 0x1, 0x2, 0x3]), None, "a guest on an Apple host");
    assert_eq!(of(APPLE, 0x1_0000, &[0x1_0000, 0x1_0001]), None);
    assert_eq!(of(APPLE, 0x0, &[]), None);
}

#[test]
fn another_maker_uses_the_bits_as_plain_affinity() {
    assert_eq!(of(0x41, 0x1_0200, &MIXED), None);
    assert_eq!(of(0x00, 0x0, &MIXED), None);
}
