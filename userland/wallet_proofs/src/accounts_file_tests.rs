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
 * still opens every account on the old path.
 */

use crate::accounts_file::{decode, encode, List, FILE_LEN, MAX_ACCOUNTS, OLD_LEN};

fn list(count: u8, open: u8) -> List {
    List { count, open, branched: 0, shown: 0 }
}

#[test]
fn every_list_the_wallet_can_hold_reads_back() {
    for count in 1..=MAX_ACCOUNTS {
        let all = (0xFFu16 >> (8 - count)) as u8;
        for open in 0..count {
            let l = List { count, open, branched: all & !1, shown: all };
            assert_eq!(decode(&encode(&l)), Some(l));
            assert_eq!(decode(&encode(&list(count, open))), Some(list(count, open)));
        }
    }
}

#[test]
fn a_version_1_file_opens_every_account_on_the_old_path() {
    let old: [u8; OLD_LEN] = [b'N', b'X', b'A', 1, 3, 1];
    assert_eq!(decode(&old), Some(list(3, 1)));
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
    assert_eq!(decode(&encode(&list(MAX_ACCOUNTS + 1, 0))), None);
    assert_eq!(decode(&encode(&list(255, 3))), None);
}

#[test]
fn a_mark_past_the_list_or_a_branch_on_account_0_is_refused() {
    assert_eq!(
        decode(&encode(&List { branched: 1, ..list(2, 0) })),
        None,
        "account 0 has one path"
    );
    assert_eq!(decode(&encode(&List { branched: 0b100, ..list(2, 0) })), None);
    assert_eq!(decode(&encode(&List { shown: 0b100, ..list(2, 0) })), None);
    assert!(decode(&encode(&List { branched: 0b10, shown: 0b11, ..list(2, 0) })).is_some());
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
    assert_eq!(decode(&good[..7]), None, "a cut file");
}

#[test]
fn eight_accounts_fill_one_owners_keyring_share() {
    // Each account holds its key and its words in the keyring store, whose
    // per-owner share is read from the keyring's own constants.
    assert_eq!(MAX_ACCOUNTS as usize * 2, crate::store::MAX_KEYS_PER_OWNER);
}
