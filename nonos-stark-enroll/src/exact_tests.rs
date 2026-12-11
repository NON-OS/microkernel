// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The exact-set check, on made-up slots and on the committed capsule tree.

use super::{check, differ, Slot};
use nonos_proof_verify::read_transcript;

fn cap(b: u8, c: u64) -> Slot {
    Slot::Capsule([b; 32], c)
}

#[test]
fn a_slot_no_shipped_capsule_fills_is_named() {
    let slots = [cap(1, 0x10), cap(2, 0x1859), cap(3, 0x20)];
    let shipped = [([1; 32], 0x10), ([3; 32], 0x20)];
    assert_eq!(differ(&slots, &shipped), (vec![1], vec![]));
}

#[test]
fn a_shipped_capsule_without_a_slot_is_named() {
    let slots = [cap(1, 0x10)];
    let shipped = [([1; 32], 0x10), ([4; 32], 0x40)];
    assert_eq!(differ(&slots, &shipped), (vec![], vec![([4; 32], 0x40)]));
}

#[test]
fn the_same_capsule_with_other_capabilities_is_another_slot() {
    let (stale, missing) = differ(&[cap(1, 0x10)], &[([1; 32], 0x11)]);
    assert_eq!((stale, missing), (vec![0], vec![([1; 32], 0x11)]));
}

#[test]
fn one_slot_fills_one_shipped_capsule() {
    let shipped = [([1; 32], 0x10), ([1; 32], 0x10)];
    assert_eq!(differ(&[cap(1, 0x10)], &shipped), (vec![], vec![([1; 32], 0x10)]));
}

#[test]
fn kernel_and_loader_slots_are_never_capsules() {
    let slots = [Slot::Kernel([1; 32]), cap(2, 0x2)];
    assert_eq!(differ(&slots, &[([2; 32], 0x2)]), (vec![0], vec![]));
}

/// The committed capsule transcript and root, as the seal reads them.
fn committed() -> (String, [u8; 32]) {
    let text = include_str!("../../nonos-data/trust/policy/zk_capsule_policy_root.bin.transcript");
    let root = include_bytes!("../../nonos-data/trust/policy/zk_capsule_policy_root.bin");
    (text.into(), *root)
}

fn shipped_of(slots: &[Slot]) -> Vec<([u8; 32], u64)> {
    slots
        .iter()
        .filter_map(|s| match s {
            Slot::Capsule(h, c) => Some((*h, *c)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_committed_tree_with_one_capsule_no_longer_shipped_is_refused() {
    let (text, root) = committed();
    let slots = read_transcript(&text).expect("the transcript reproduces its root").slots;
    let mut shipped = shipped_of(&slots);
    assert_eq!(check(&text, &root, &shipped), Ok(slots.len()));
    let gone = shipped.len() / 2;
    shipped.remove(gone);
    let why = check(&text, &root, &shipped).expect_err("a stale slot is refused");
    assert!(why.contains(&format!("slot {gone} holds no shipped capsule")), "{why}");
}

#[test]
fn the_committed_tree_with_a_capsule_it_does_not_hold_is_refused() {
    let (text, root) = committed();
    let mut shipped = shipped_of(&read_transcript(&text).unwrap().slots);
    shipped.push(([0xee; 32], 0x1));
    let why = check(&text, &root, &shipped).expect_err("a capsule without a slot is refused");
    assert!(why.contains("holds no slot"), "{why}");
}

#[test]
fn another_root_is_refused() {
    let (text, mut root) = committed();
    root[0] ^= 1;
    let shipped = shipped_of(&read_transcript(&text).unwrap().slots);
    assert!(check(&text, &root, &shipped).unwrap_err().contains("is for root"));
}
