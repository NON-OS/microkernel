// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::Slot;

#[test]
fn a_build_reads_its_own_value_and_the_slot_empties_at_its_end() {
    let slot = Slot::new();
    assert!(slot.get().is_none());
    let held = slot.hold(1).unwrap();
    assert_eq!(slot.get().as_deref(), Some(&1));
    drop(held);
    assert!(slot.get().is_none());
}

#[test]
fn a_second_build_takes_the_slot_after_the_first() {
    let slot = Slot::new();
    drop(slot.hold("first").unwrap());
    let second = slot.hold("second").unwrap();
    assert_eq!(slot.get().as_deref(), Some(&"second"));
    drop(second);
}

#[test]
fn a_build_inside_a_build_is_refused_and_leaves_the_first() {
    let slot = Slot::new();
    let first = slot.hold(1).unwrap();
    assert_eq!(
        slot.hold(2).err().as_deref(),
        Some("a cargo build already runs in this process (EBUSY)")
    );
    assert_eq!(slot.get().as_deref(), Some(&1));
    drop(first);
    assert!(slot.hold(3).is_ok());
}

#[test]
fn a_build_that_panics_still_empties_the_slot() {
    static SLOT: Slot<u8> = Slot::new();
    let ran = std::panic::catch_unwind(|| {
        let _held = SLOT.hold(1).unwrap();
        panic!("a build that panics");
    });
    assert!(ran.is_err());
    assert!(SLOT.get().is_none());
    assert!(SLOT.hold(2).is_ok(), "the next build starts");
}
