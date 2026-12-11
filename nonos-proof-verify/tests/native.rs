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

//! A capsule under a v5 trailer: the path folded natively, bound to its
//! slot, with no STARK, and what a v1 path of the same siblings is now.

mod common;

use common::*;

#[test]
fn a_capsule_under_a_development_root_is_native_and_never_a_release() {
    let base = [
        "capsule",
        "--root",
        &fx("dev_root.bin"),
        "--image",
        &fx("a.elf"),
        "--caps",
        "18",
        &fx("a.dev"),
    ];
    let b_elf = fx("b.elf");
    let (c, v) = json(&base);
    assert_eq!(c, 0, "{v}");
    assert_eq!(v["results"][0]["proof"], "native");
    assert_eq!(v["release"], false, "a development root is never a release");
    // The siblings of slot 1 under the v1 magic: a capsule leaf has its slot
    // in it now, so the old slot-free leaf folds to nothing, even with
    // --allow-dev.
    let d = std::env::temp_dir().join("nonos-proof-verify-v1-capsule");
    std::fs::create_dir_all(&d).unwrap();
    let mut v1 = std::fs::read(fx("b.dev")).unwrap();
    v1[..8].copy_from_slice(b"NZKPATH1");
    let lifted = d.join("b.v1");
    std::fs::write(&lifted, v1).unwrap();
    let mut allowed = base.to_vec();
    allowed[4] = &b_elf;
    allowed[6] = "59";
    allowed[7] = lifted.to_str().unwrap();
    allowed.push("--allow-dev");
    let (c, v) = json(&allowed);
    assert_eq!(c, 1, "{v}");
    assert_eq!(v["release"], false);
}

#[cfg(feature = "release-roots")]
#[test]
fn the_transcript_names_the_kind_of_a_native_boot_slot() {
    use nonos_attest_path::{digest_to_bytes, encode_v5, leaf_at, pad_leaf, Kind, Poseidon, Tree};
    use nonos_proof_verify::{hex, in_slot, read_transcript, Outcome, Proof, Slot, NATIVE_HEADER};

    let slot = Slot::Kernel([9; 32]);
    let seed = [5; 32];
    let h = Poseidon::new();
    let mut leaves: Vec<_> = (0..256).map(|i| pad_leaf(&h, &seed, i)).collect();
    leaves[0] = leaf_at(&h, slot.kind(), &slot.context(), 0).expect("native leaf");
    let tree = Tree::commit(&h, &leaves, 8).expect("native tree");
    let root = digest_to_bytes(&tree.root().expect("root"));
    let native = encode_v5(&tree, 0).expect("native path");
    let old = tree.trailer(0).expect("legacy path shape");
    let text = format!(
        "{NATIVE_HEADER}\ndepth 8\npolicy_epoch 1\nboot_epoch 1\npad_seed {}\nslot 0 kernel {}\nroot {}\n",
        hex(&seed), hex(slot.measurement()), hex(&root)
    );
    let tr = read_transcript(&text).expect("native transcript");
    let report = in_slot(&tr, "native", &native, true);
    assert_eq!(report.kind, Some(Kind::Kernel));
    assert!(matches!(report.outcome, Outcome::Verified(Proof::PathOnly)));
    assert!(matches!(in_slot(&tr, "release", &native, false).outcome, Outcome::Failed(_)));
    assert!(matches!(in_slot(&tr, "legacy", &old, true).outcome, Outcome::Failed(_)));
}
