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

//! The kept keys as a read and a write come to (local_keep/plain/kept.rs):
//! a file vfs did not read is asked again and never taken for none, which
//! the next save would write over the kept keys; an absent one is none; and
//! a write that missed the disk answers so, never as kept.

use crate::local_keep::{encode_keys, kept_status, keys_read, may_restore, KeysRead};

#[test]
fn a_keys_file_vfs_did_not_read_is_asked_again_not_taken_for_none() {
    for why in ["vfs ipc failed", "operation failed", "access denied", "busy"] {
        assert_eq!(keys_read(Err(why)), KeysRead::Unread, "{why}");
    }
}

#[test]
fn an_absent_keys_file_is_none_and_a_whole_one_its_keys() {
    assert_eq!(keys_read(Err("not found")), KeysRead::Keys(Vec::new()));
    let keys = vec![[7u8; 32], [8u8; 32]];
    assert_eq!(keys_read(Ok(encode_keys(&keys))), KeysRead::Keys(keys));
    assert!(matches!(keys_read(Ok(b"NOPE".to_vec())), KeysRead::Refused(_)));
}

#[test]
fn the_files_are_read_only_once_vfs_says_its_store_is_loaded() {
    assert!(may_restore(Ok(true)));
    assert!(!may_restore(Ok(false)));
    assert!(!may_restore(Err(-11)), "a vfs that did not answer said nothing");
}

#[test]
fn a_write_that_missed_the_disk_is_not_answered_as_kept() {
    assert_eq!(kept_status(true, -5), 0);
    assert_eq!(kept_status(false, -5), -5);
}
