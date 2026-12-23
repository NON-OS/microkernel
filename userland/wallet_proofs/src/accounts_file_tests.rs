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

/*
 * The account file the wallet keeps beside its vault: what it writes reads
 * back the same, nothing else reads as a list of accounts, so a damaged file
 * opens account 0 alone rather than a wrong account, and a version 1 file
 * still opens accounts 1, 2, ... on the old path.
 */

use crate::accounts_file::{
    decode, encode, free_branch, List, BRANCH, FILE_LEN, MAX_ACCOUNTS, OLD_LEN, V2_LEN,
};

fn list(count: u8, open: u8) -> List {
    let paths = core::array::from_fn(|p| if p + 1 < count as usize { p as u8 + 1 } else { 0 });
    List { count, open, shown: 0, paths, history: 0 }
}

#[test]
fn every_list_the_wallet_can_hold_reads_back() {
    for count in 1..=MAX_ACCOUNTS {
        for open in 0..count {
            let mut l = list(count, open);
            l.shown = (0xFFu16 >> (8 - count)) as u8;
            l.paths.iter_mut().take(count as usize - 1).for_each(|b| *b |= BRANCH);
            assert_eq!(decode(&encode(&l)), Some(l));
            assert_eq!(decode(&encode(&list(count, open))), Some(list(count, open)));
        }
    }
}

#[test]
fn both_paths_of_one_index_and_any_order_are_kept() {
    let l = List { count: 3, open: 2, shown: 0, paths: [1, 1 | BRANCH, 0, 0, 0, 0, 0], history: 7 };
    assert_eq!(decode(&encode(&l)), Some(l));
    assert_eq!(l.path(1), (1, false));
    assert_eq!(l.path(2), (1, true));
    let gaps =
        List { count: 3, open: 0, shown: 0, paths: [3 | BRANCH, 7, 0, 0, 0, 0, 0], history: 0 };
    assert_eq!(decode(&encode(&gaps)), Some(gaps));
    assert_eq!(gaps.path(0), (0, false), "account 0 has one path");
}

#[test]
fn a_version_1_file_opens_accounts_on_the_old_path() {
    let old: [u8; OLD_LEN] = [b'N', b'X', b'A', 1, 3, 1];
    let l = decode(&old).expect("version 1");
    assert_eq!(l, list(3, 1));
    assert_eq!((l.path(1), l.path(2)), ((1, false), (2, false)));
    let mut wrong = old;
    wrong[3] = 2;
    assert_eq!(decode(&wrong), None, "six bytes are only version 1");
}

#[test]
fn an_open_account_outside_the_list_is_refused() {
    for count in 1..=MAX_ACCOUNTS {
        assert_eq!(decode(&encode(&list(count, count))), None);
    }
}

#[test]
fn no_accounts_or_too_many_is_refused() {
    assert_eq!(decode(&encode(&list(0, 0))), None);
    assert_eq!(decode(&encode(&List { count: MAX_ACCOUNTS + 1, ..list(8, 0) })), None);
    assert_eq!(decode(&encode(&List { count: 255, open: 3, ..list(8, 0) })), None);
}

#[test]
fn a_bad_path_or_mark_is_refused() {
    let two = list(2, 0);
    let refused = [
        List { paths: [0, 0, 0, 0, 0, 0, 0], ..two },
        List { paths: [0x7F, 0x7F, 0, 0, 0, 0, 0], ..two },
        List { paths: [BRANCH, 0, 0, 0, 0, 0, 0], ..two },
        List { paths: [1, 2, 0, 0, 0, 0, 0], ..two },
        List { shown: 0b100, ..two },
        List { count: 3, paths: [2, 2, 0, 0, 0, 0, 0], ..two },
    ];
    for (i, l) in refused.iter().enumerate() {
        assert_eq!(decode(&encode(l)), None, "case {i}");
    }
}

#[test]
fn any_other_bytes_are_not_a_list() {
    let good = encode(&list(3, 1));
    for at in 0..4 {
        let mut bad = good;
        bad[at] ^= 0x20;
        assert_eq!(decode(&bad), None, "byte {at} changed");
    }
    assert_eq!(decode(&[0u8; FILE_LEN]), None);
    assert_eq!(decode(&good[..FILE_LEN - 1]), None, "a cut file");
}

#[test]
fn eight_accounts_fill_one_owners_keyring_share() {
    // Each account holds its key and its words in the keyring store, whose
    // per-owner share is read from the keyring's own constants.
    assert_eq!(MAX_ACCOUNTS as usize * 2, crate::store::MAX_KEYS_PER_OWNER);
}

#[test]
fn a_new_account_takes_the_lowest_branch_free() {
    assert_eq!(free_branch(&[(0, false)]), Some(1));
    assert_eq!(free_branch(&[(0, false), (1, false), (2, false)]), Some(1), "old path keys differ");
    assert_eq!(free_branch(&[(0, false), (1, true), (3, true)]), Some(2));
    let all: Vec<(u8, bool)> = (1..=7).map(|i| (i, true)).collect();
    assert_eq!(free_branch(&all), Some(8));
    let all: Vec<(u8, bool)> = (1..=127).map(|i| (i, true)).collect();
    assert_eq!(free_branch(&all), None);
}

/* A wallet listed m/44'/60'/0'/0/1 before the Private side sent from it:
 * the account stays in the list, open or not, so what it holds stays in
 * view on the Ethereum side. Only the scan of a new restore leaves it out. */
#[test]
fn an_older_list_keeps_account_1_on_the_old_path_in_view() {
    let mut l = list(3, 1);
    l.paths[0] = 1;
    let back = decode(&encode(&l)).expect("reads back");
    assert_eq!(back.path(1), (1, false), "m/44'/60'/0'/0/1 stays listed");
    assert_eq!(back.open, 1, "and stays the open account");
    let old = decode(&[b'N', b'X', b'A', 1, 2, 1]).expect("version 1");
    assert_eq!((old.path(1), old.open), ((1, false), 1), "a version 1 file keeps it too");
}

#[test]
fn only_the_scan_leaves_the_settle_path_out() {
    const W: &str = "../../capsule_wallet_nonos/src/wallet/accounts/";
    let files = [
        ("add.rs", include_str!("../../capsule_wallet_nonos/src/wallet/accounts/add.rs")),
        ("open.rs", include_str!("../../capsule_wallet_nonos/src/wallet/accounts/open.rs")),
        ("restore.rs", include_str!("../../capsule_wallet_nonos/src/wallet/accounts/restore.rs")),
        ("file.rs", include_str!("../../capsule_wallet_nonos/src/wallet/accounts/file.rs")),
        ("account.rs", include_str!("../../capsule_wallet_nonos/src/wallet/accounts/account.rs")),
    ];
    for (name, src) in files {
        assert!(!src.contains("is_settle_path"), "{W}{name} drops no listed account");
    }
    let scan = include_str!("../../capsule_wallet_nonos/src/wallet/accounts/scan_run.rs");
    assert_eq!(scan.matches("is_settle_path(").count(), 1, "only a new address found");
}

#[test]
fn a_version_2_file_opens_with_no_history_owed() {
    let whole = encode(&List { history: 9, ..list(3, 1) });
    let mut old: [u8; V2_LEN] = *whole.first_chunk().expect("longer");
    old[3] = 2;
    assert_eq!(decode(&old), Some(list(3, 1)));
    old[3] = 3;
    assert_eq!(decode(&old), None, "a version 3 cut short");
}
