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

//! The three times of a file: birth is stamped once and nothing moves it, access
//! is kept relatime, and OP_SETTIMES sets access and modification as
//! utimensat does, leaving an omitted one as it was.

use crate::vfs_store::{relatime_due, Store, StoreError, Times};

const PID: u32 = 1;
const DAY: u64 = 86_400_000;

fn put(s: &mut Store, path: &str, data: &[u8]) {
    let fd = s.open(path, PID, true, false, true, false, true).expect("open create");
    s.write(fd, PID, data).expect("write");
    s.close(fd, PID).expect("close");
}

fn read_all(s: &mut Store, path: &str) {
    let fd = s.open(path, PID, false, false, false, false, true).expect("open read");
    s.read(fd, PID, 64).expect("read");
    s.close(fd, PID).expect("close");
}

#[test]
fn a_new_file_is_born_accessed_and_modified_at_once() {
    let mut s = Store::new();
    put(&mut s, "/f", b"");
    let t = s.times("/f").unwrap();
    assert!(t.born > 0 && t.accessed == t.born, "{t:?}");
    assert!(t.modified >= t.born, "the write after the create may move it: {t:?}");
}

#[test]
fn a_write_moves_modification_and_never_birth() {
    let mut s = Store::new();
    put(&mut s, "/f", b"a");
    let before = s.times("/f").unwrap();
    put(&mut s, "/f", b"bb");
    let after = s.times("/f").unwrap();
    assert!(after.modified > before.modified);
    assert_eq!(after.born, before.born);
    assert_eq!(s.stat("/f").unwrap().2, after.modified, "stat and times agree");
}

#[test]
fn a_read_moves_access_only_when_relatime_says() {
    let mut s = Store::new();
    put(&mut s, "/f", b"x");
    s.set_times("/f", Some(5), Some(10)).unwrap();
    read_all(&mut s, "/f");
    let read = s.times("/f").unwrap().accessed;
    assert!(read > 10, "older than the modification, so the read moved it");
    read_all(&mut s, "/f");
    assert_eq!(s.times("/f").unwrap().accessed, read, "newer and under a day: kept");
}

#[test]
fn relatime_refreshes_a_stale_or_older_access_time() {
    assert!(relatime_due(100, 100, 101), "not newer than the modification");
    assert!(relatime_due(50, 100, 101));
    assert!(!relatime_due(200, 100, 201));
    assert!(!relatime_due(200, 100, 200 + DAY - 1));
    assert!(relatime_due(200, 100, 200 + DAY));
    assert!(!relatime_due(200, 100, 0), "a clock behind the stamp never wraps");
}

#[test]
fn set_times_sets_each_given_time_and_leaves_an_omitted_one() {
    let mut s = Store::new();
    put(&mut s, "/f", b"x");
    let born = s.times("/f").unwrap().born;
    s.set_times("/f", Some(1_000), Some(2_000)).unwrap();
    assert_eq!(s.times("/f").unwrap(), Times { accessed: 1_000, modified: 2_000, born });
    s.set_times("/f", None, Some(3_000)).unwrap();
    assert_eq!(s.times("/f").unwrap(), Times { accessed: 1_000, modified: 3_000, born });
    s.set_times("/f", Some(4_000), None).unwrap();
    assert_eq!(s.times("/f").unwrap(), Times { accessed: 4_000, modified: 3_000, born });
}

#[test]
fn a_directory_keeps_times_too_and_a_missing_path_is_not_found() {
    let mut s = Store::new();
    s.mkdir("/d", PID).unwrap();
    s.set_times("/d", Some(7), Some(8)).unwrap();
    assert_eq!((s.times("/d").unwrap().accessed, s.stat("/d").unwrap().2), (7, 8));
    assert_eq!(s.set_times("/nope", Some(1), None), Err(StoreError::NotFound));
    assert_eq!(s.times("/nope"), Err(StoreError::NotFound));
}
