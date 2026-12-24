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

//! What a program reads of the MkBootFacts record is what the kernel wrote,
//! and no other bytes read as one.

use super::facts_record::{encode, FACTS_LEN};
use super::libc_facts_record::{
    parse_boot_facts, FloorKeeper, KeyClass, RollbackRecord, BOOT_FACTS_LEN,
};
use super::rollback_rule::{RollbackFacts, RollbackRefusal};

fn facts(state: u8) -> RollbackFacts {
    RollbackFacts { index: 14, floor: u64::MAX - 1, state, scheme: 3, key_class: 1 }
}

#[test]
fn a_program_reads_the_index_and_floor_the_kernel_wrote() {
    assert_eq!(BOOT_FACTS_LEN, FACTS_LEN);
    let keepers = [FloorKeeper::Nobody, FloorKeeper::Disk, FloorKeeper::Tpm];
    let keys = KeyClass::Release;
    for (state, keeper) in (0u8..).zip(keepers) {
        let read = parse_boot_facts(&encode(Some(Ok(facts(state))), true, 6));
        let want = RollbackRecord::Checked { keeper, index: 14, floor: u64::MAX - 1, keys };
        assert_eq!(read, Some(want));
    }
    assert_eq!(parse_boot_facts(&encode(None, true, 9)), Some(RollbackRecord::Absent));
    let refused = encode(Some(Err(RollbackRefusal::Version)), false, 0);
    assert_eq!(parse_boot_facts(&refused), Some(RollbackRecord::Refused));
}

#[test]
fn a_program_reads_whose_keys_signed_the_kernel() {
    let classes = [KeyClass::Unsaid, KeyClass::Release, KeyClass::Development];
    for (key_class, want) in (0u8..).zip(classes) {
        let facts = RollbackFacts { key_class, ..facts(2) };
        match parse_boot_facts(&encode(Some(Ok(facts)), true, 0)) {
            Some(RollbackRecord::Checked { keys, .. }) => assert_eq!(keys, want),
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn bytes_no_kernel_writes_are_not_read_as_a_record() {
    let good = encode(Some(Ok(facts(2))), true, 0);
    for (at, value) in [(0, 2), (2, 33), (4, 3), (24, 3), (25, 3), (26, 1), (31, 1)] {
        let mut r = good;
        r[at] = value;
        assert_eq!(parse_boot_facts(&r), None, "byte {at}");
    }
    for status in [0, 1] {
        let mut r = good;
        r[25] = status;
        assert_eq!(parse_boot_facts(&r), None, "values beside no record");
    }
    assert_eq!(parse_boot_facts(&good[..31]), None);
    assert_eq!(parse_boot_facts(&[0; 32]), None);
}
