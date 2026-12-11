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
//! The record keys, one partition per label.
//! An amnesic session: its table works as any other while it lives, and
//! no sealed copy of it can be made, so nothing it remembered can be read
//! after it.

use alloc::vec;

use super::fixtures::{key, sealed, PROJECT_A};
use super::table::{NONCE, ROOT};
use crate::{open, open_table, seal_table, KeyTable, MemoryError, RecordId};

#[test]
fn an_amnesic_table_is_never_sealed() {
    let mut keys = KeyTable::amnesic();
    assert_eq!(seal_table(&keys, 1, &ROOT, &NONCE).err(), Some(MemoryError::Amnesic));
    sealed(&mut keys, PROJECT_A, 0, 1, b"terminal: cargo test");
    assert_eq!(seal_table(&keys, 1, &ROOT, &NONCE).err(), Some(MemoryError::Amnesic));
    keys.forget_label(PROJECT_A);
    assert_eq!(seal_table(&keys, 2, &ROOT, &NONCE).err(), Some(MemoryError::Amnesic));
}

#[test]
fn it_opens_its_own_records_while_the_session_lives() {
    let mut keys = KeyTable::amnesic();
    let blob = sealed(&mut keys, PROJECT_A, 0, 1, b"edit to src/main.rs");
    let mut out = vec![0u8; 64];
    let (_, n) = open(&keys, &blob, &mut out).expect("the session reads what it wrote");
    assert_eq!(&out[..n], b"edit to src/main.rs");
    assert!(keys.forget(PROJECT_A, RecordId(0)));
    assert_eq!(open(&keys, &blob, &mut out).map(|(_, n)| n), Err(MemoryError::NoKey));
}

#[test]
fn a_record_of_the_session_opens_under_no_table_from_a_disk() {
    let mut session = KeyTable::amnesic();
    let blob = sealed(&mut session, PROJECT_A, 0, 1, b"note: renew the lease");
    // What a disk can hold is a table sealed before or beside the session.
    let mut kept = KeyTable::new();
    assert_eq!(kept.insert(PROJECT_A, RecordId(0), key(2)), Ok(()));
    let on_disk = seal_table(&kept, 1, &ROOT, &NONCE).expect("an ordinary table seals");
    drop(session);
    let back = open_table(&ROOT, &on_disk, 1).expect("opens").keys;
    let mut out = vec![0u8; 64];
    assert_eq!(open(&back, &blob, &mut out).map(|(_, n)| n), Err(MemoryError::AuthFailed));
    assert_eq!(open(&KeyTable::new(), &blob, &mut out).map(|(_, n)| n), Err(MemoryError::NoKey));
}

#[test]
fn a_table_opened_from_a_disk_is_not_amnesic() {
    let sealed = seal_table(&KeyTable::new(), 1, &ROOT, &NONCE).expect("seals");
    let back = open_table(&ROOT, &sealed, 1).expect("opens").keys;
    assert!(!back.is_amnesic() && !KeyTable::new().is_amnesic());
    assert!(KeyTable::amnesic().is_amnesic());
    assert!(seal_table(&back, 2, &ROOT, &NONCE).is_ok());
}
