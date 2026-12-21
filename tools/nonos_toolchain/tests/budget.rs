// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The budgets the packer keeps and the ceiling of the region: a name no
//! image ships has none, a bundle past its own fails naming its size, and
//! a region past the ceiling is refused.

use nonos_toolchain::{budget, pack, region_under, Leaf, PackError, BUDGETS, CEILING};
use nonos_toolchain_bundle::{
    bundle_len, write, Item, Kind, Mode, Name, Record, CHUNK, HASH_BUDGET, HASH_LEN, LIST_LEN,
};

#[test]
fn every_budget_names_a_bundle_and_all_fit_the_ceiling_at_once() {
    let mut sum = LIST_LEN as u64;
    for (name, bytes) in BUDGETS {
        assert_eq!(Name::parse(name).map(|n| n.as_str().len()), Ok(name.len()), "{name}");
        assert_eq!(budget(name), Some(bytes));
        sum += bytes + 4096;
    }
    assert!(sum <= CEILING, "{sum} past {CEILING}");
    assert!(BUDGETS.windows(2).all(|w| w[0].0 < w[1].0), "sorted, none twice");
    let hashes = CEILING.div_ceil(CHUNK) * HASH_LEN as u64;
    assert!(hashes <= HASH_BUDGET, "the hashes of a full region pass what the kernel holds");
}

#[test]
fn name_no_image_ships_has_no_budget() {
    assert_eq!(budget("cobol"), None);
    assert_eq!(budget(""), None);
    assert_eq!(budget("Rust"), None);
}

#[test]
fn bundle_past_its_kept_budget_fails_naming_its_size() {
    let limit = budget("lua").expect("lua");
    let leaf = |size: u64| Leaf {
        path: "lua".to_owned(),
        kind: Kind::File,
        mode: Mode::Program,
        bytes: vec![0; usize::try_from(size).expect("size")],
    };
    let Err(PackError::OverBudget { size, budget, largest }) =
        pack("lua", &[leaf(limit)], &[], limit)
    else {
        panic!("a bundle of its whole budget in payload passes it with its table");
    };
    assert!(size > limit && budget == limit);
    assert_eq!(largest, [("lua".to_owned(), limit)]);
    assert!(pack("lua", &[leaf(limit / 2)], &[], limit).is_ok());
}

#[test]
fn region_past_the_ceiling_is_refused_naming_its_size() {
    let item =
        Item { path: "f", kind: Kind::File, mode: Mode::Data, bytes: &[1; 9000], root: [0; 32] };
    let file = write("go", &[item]).expect("write").0;
    let len = LIST_LEN as u64 + bundle_len(&Record::of(&file).expect("record")).expect("len");
    let len = len.next_multiple_of(4096);
    assert_eq!(region_under(std::slice::from_ref(&file), len).map(|r| r.len() as u64), Ok(len));
    let refused = region_under(&[file], len - 1);
    assert_eq!(refused, Err(PackError::OverCeiling { size: len, ceiling: len - 1 }));
}
