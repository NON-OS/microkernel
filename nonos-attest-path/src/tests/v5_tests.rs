// NONOS Operating System (AGPL-3.0-or-later)

//! The v5 gate on a tree of 256 slots built with slot-bound leaves: every
//! enrolled slot opens at its own context and slot, and every other byte of
//! the trailer, the context, the kind or the slot is a refusal.

use crate::context::capsule_context;
use crate::leaf::{pad_leaf, Kind};
use crate::params::Digest;
use crate::poseidon::Poseidon;
use crate::trailer::digest_to_bytes;
use crate::tree::Tree;
use crate::v5::{encode_v5, leaf_at, verify_v5, DEPTH_V5, LEN_V5};
use alloc::vec::Vec;

fn ctx(n: u8) -> [u8; 48] {
    capsule_context(&[n; 32], 0x7 + n as u64, 1)
}

/// Slots 0..5 hold capsules 0..5, the rest pads.
fn enrolled() -> ([u8; 32], Tree) {
    let h = Poseidon::new();
    let leaves: Vec<Digest> = (0..256u32)
        .map(|i| match i {
            0..=4 => leaf_at(&h, Kind::Capsule, &ctx(i as u8), i as u8).unwrap(),
            _ => pad_leaf(&h, &[9; 32], i),
        })
        .collect();
    let tree = Tree::commit(&h, &leaves, DEPTH_V5).unwrap();
    (digest_to_bytes(&tree.root().unwrap()), tree)
}

#[test]
fn every_enrolled_slot_opens_at_its_own_context_alone() {
    let (root, tree) = enrolled();
    for s in 0..5u8 {
        let t = encode_v5(&tree, s).unwrap();
        assert_eq!(t.len(), LEN_V5);
        assert!(verify_v5(&root, Kind::Capsule, &ctx(s), &t), "slot {s}");
        assert!(!verify_v5(&root, Kind::Capsule, &ctx(s + 1), &t), "another context, slot {s}");
        assert!(!verify_v5(&root, Kind::Kernel, &ctx(s), &t), "another kind, slot {s}");
    }
}

#[test]
fn the_leaf_moves_with_the_slot_and_a_slot_byte_changed_is_refused() {
    let h = Poseidon::new();
    assert_ne!(leaf_at(&h, Kind::Capsule, &ctx(1), 1), leaf_at(&h, Kind::Capsule, &ctx(1), 2));
    let (root, tree) = enrolled();
    let mut t = encode_v5(&tree, 1).unwrap();
    for other in [0u8, 2, 3, 129, 255] {
        *t.last_mut().unwrap() = other;
        assert!(!verify_v5(&root, Kind::Capsule, &ctx(1), &t), "slot byte {other}");
    }
}

#[test]
fn every_malformed_trailer_is_refused() {
    let (root, tree) = enrolled();
    let good = encode_v5(&tree, 2).unwrap();
    let c = ctx(2);
    let mut v1 = good.clone();
    v1[..8].copy_from_slice(b"NZKPATH1");
    assert!(!verify_v5(&root, Kind::Capsule, &c, &v1), "the v1 magic");
    let mut depth = good.clone();
    depth[8] = 7;
    assert!(!verify_v5(&root, Kind::Capsule, &c, &depth), "a depth byte of 7");
    let mut longer = good.clone();
    longer.push(0);
    assert!(!verify_v5(&root, Kind::Capsule, &c, &longer), "a trailing byte");
    assert!(!verify_v5(&root, Kind::Capsule, &c, &good[..LEN_V5 - 1]), "one byte short");
    let mut flipped = good.clone();
    flipped[9 + 3 * 32] ^= 1;
    assert!(!verify_v5(&root, Kind::Capsule, &c, &flipped), "a sibling bit");
    let mut wide = good.clone();
    wide[9..17].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(!verify_v5(&root, Kind::Capsule, &c, &wide), "a non-canonical word");
    assert!(!verify_v5(&[0; 32], Kind::Capsule, &c, &good), "a zero root");
    assert!(!verify_v5(&root, Kind::Pad, &c, &good), "the pad kind");
}

/*
 * The second-preimage shape: the node above slots 0 and 1, offered where a
 * leaf goes, with the seven siblings above it. The depth byte is fixed at 8,
 * so the seven-level path is refused before any hash; and the gate never
 * takes a leaf value, so no context makes the node its leaf.
 */
#[test]
fn a_node_presented_as_a_leaf_is_refused() {
    let (root, tree) = enrolled();
    let full = encode_v5(&tree, 0).unwrap();
    let mut seven = Vec::from(&full[..8]);
    seven.push(7);
    seven.extend_from_slice(&full[9 + 32..9 + 8 * 32]);
    seven.push(0);
    assert!(!verify_v5(&root, Kind::Capsule, &ctx(0), &seven));
    let mut shifted = full.clone();
    shifted.copy_within(9 + 32..9 + 8 * 32, 9);
    assert!(!verify_v5(&root, Kind::Capsule, &ctx(0), &shifted));
}

/*
 * The v1 leaf had no slot word, so word 6 was 0 there; v5 puts slot + 1 in
 * it. So no v5 leaf equals a v1 leaf, at slot 0 or any other, and the v1
 * path of any slot, siblings and all, folds to nothing under a v5 root.
 */
#[test]
fn a_v1_path_at_any_slot_slot_0_included_does_not_fold_under_a_v5_root() {
    use crate::leaf::leaf;
    use crate::verify::verify;
    let h = Poseidon::new();
    let (root, tree) = enrolled();
    for s in 0..5u8 {
        let v1_leaf = leaf(&h, Kind::Capsule, &ctx(s)).unwrap();
        assert_ne!(Some(v1_leaf), leaf_at(&h, Kind::Capsule, &ctx(s), s), "slot {s}");
        let mut v1 = encode_v5(&tree, s).unwrap();
        v1[..8].copy_from_slice(b"NZKPATH1");
        assert!(!verify(&root, DEPTH_V5, Kind::Capsule, &ctx(s), &v1), "slot {s}");
    }
}
