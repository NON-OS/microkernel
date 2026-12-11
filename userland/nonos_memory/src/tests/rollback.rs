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
//! A sealed table kept from before a forget, once the counter has moved.

use alloc::vec;

use super::fixtures::{five, PROJECT_A};
use super::table::{NONCE, ROOT};
use crate::{open, open_table, seal_table, MemoryError, RecordId};

#[test]
fn an_older_copy_is_refused_once_the_counter_moves() {
    let (mut keys, blobs) = five();
    let before = seal_table(&keys, 1, &ROOT, &NONCE).expect("seals");
    keys.forget(PROJECT_A, RecordId(1));
    let after = seal_table(&keys, 2, &ROOT, &[0x44; 12]).expect("seals");
    let floor = 2;
    let r = open_table(&ROOT, &before, floor).map(|o| o.generation);
    assert_eq!(r, Err(MemoryError::Stale { generation: 1, floor: 2 }));
    let now = open_table(&ROOT, &after, floor).expect("the newest table opens");
    assert_eq!(now.generation, 2);
    let mut out = vec![0u8; 64];
    let forgotten = open(&now.keys, &blobs[1], &mut out).map(|(_, n)| n);
    assert_eq!(forgotten, Err(MemoryError::NoKey));
}

#[test]
fn stopped_before_the_counter_moves_the_new_table_opens() {
    let (mut keys, _) = five();
    keys.forget(PROJECT_A, RecordId(0));
    let after = seal_table(&keys, 2, &ROOT, &NONCE).expect("seals");
    let opened = open_table(&ROOT, &after, 1).expect("above the floor opens");
    assert_eq!(opened.generation, 2, "the caller advances the counter to this");
    assert_eq!(opened.keys.len(), 4);
}

#[test]
fn a_table_at_the_floor_opens_and_one_below_does_not() {
    let (keys, _) = five();
    for generation in [0u64, 5, u64::MAX] {
        let sealed = seal_table(&keys, generation, &ROOT, &NONCE).expect("seals");
        assert!(open_table(&ROOT, &sealed, generation).is_ok(), "at {generation}");
        if generation < u64::MAX {
            let r = open_table(&ROOT, &sealed, generation + 1).map(|o| o.generation);
            assert_eq!(r, Err(MemoryError::Stale { generation, floor: generation + 1 }));
        }
    }
}
