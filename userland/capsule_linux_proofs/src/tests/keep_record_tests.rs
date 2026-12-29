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

//! A kept home's records (capsule_linux/src/linux/keep/record.rs): sealed
//! under the home key with a nonce of their own, opened only at the place
//! they were sealed for, and their steps taken over the home's files.

use crate::linux::keep::record::*;
use crate::linux::keep::wire::{DELTA, SNAPSHOT};

const KEY: [u8; 32] = [0x42; 32];
const HOME: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

fn at(kind: u8, seq: u64, prev: [u8; 32]) -> Place {
    Place { home: HOME, kind, seq, prev }
}

fn steps() -> Vec<Step> {
    vec![
        Step::Write { path: b"/root/.simplex/db".to_vec(), offset: 4096, bytes: vec![9; 100] },
        Step::Size { path: b"/root/.simplex/db".to_vec(), size: 8192 },
        Step::Remove { path: b"/root/.simplex/db-journal".to_vec() },
    ]
}

#[test]
fn steps_read_back_as_written() {
    let plain = encode(&steps()).unwrap();
    assert_eq!(decode(&plain), Some(steps()));
    assert_eq!(decode(&plain[..plain.len() - 1]), None, "cut short");
    assert_eq!(decode(&[9, 1, 0, b'x']), None, "no step 9");
    assert_eq!(encode(&[Step::Remove { path: vec![] }]), None, "no path");
    assert_eq!(encode(&[Step::Remove { path: vec![b'a'; PATH_MAX + 1] }]), None);
    assert_eq!(decode(&[]), Some(vec![]));
}

#[test]
fn a_record_opens_only_where_it_was_sealed() {
    let plain = encode(&steps()).unwrap();
    let p = at(DELTA, 7, [5; 32]);
    let sealed = seal(&KEY, &[1; NONCE], &p, &plain).unwrap();
    assert_eq!(seq_of(&sealed), Some(7));
    assert_eq!(open(&KEY, &p, &sealed), Ok(plain.clone()));
    assert_eq!(open(&[0x43; 32], &p, &sealed), Err(Refused::Sealed), "another key");
    assert_eq!(
        open(&KEY, &Place { home: [0; 8], ..p }, &sealed),
        Err(Refused::Sealed),
        "another home"
    );
    assert_eq!(open(&KEY, &Place { kind: SNAPSHOT, ..p }, &sealed), Err(Refused::Sealed));
    assert_eq!(open(&KEY, &Place { seq: 8, ..p }, &sealed), Err(Refused::Sealed), "another number");
    assert_eq!(
        open(&KEY, &Place { prev: [6; 32], ..p }, &sealed),
        Err(Refused::Sealed),
        "out of order"
    );
    assert_eq!(open(&KEY, &p, &sealed[..sealed.len() - 1]), Err(Refused::Sealed), "cut short");
    let mut renumbered = sealed.clone();
    renumbered[4..12].copy_from_slice(&8u64.to_le_bytes());
    assert_eq!(
        open(&KEY, &Place { seq: 8, ..p }, &renumbered),
        Err(Refused::Sealed),
        "its number changed"
    );
    let mut flipped = sealed.clone();
    flipped[HEAD + 3] ^= 1;
    assert_eq!(open(&KEY, &p, &flipped), Err(Refused::Sealed));
    assert_ne!(seal(&KEY, &[2; NONCE], &p, &plain).unwrap(), sealed, "a nonce of its own");
    assert_eq!(seq_of(b"NKR0\x07\0\0\0\0\0\0\0"), None);
    assert_ne!(hash(&sealed), hash(&flipped));
}

#[test]
fn steps_are_taken_over_the_files_as_a_file_system_would() {
    let mut files = Files::new();
    apply(&mut files, &steps(), 1 << 20).unwrap();
    let db = &files[&b"/root/.simplex/db"[..]];
    assert_eq!(db.len(), 8192);
    assert!(db[..4096].iter().all(|b| *b == 0), "a gap is zeros");
    assert_eq!(&db[4096..4196], &[9u8; 100][..]);
    let cut = [Step::Size { path: b"/root/.simplex/db".to_vec(), size: 10 }];
    apply(&mut files, &cut, 1 << 20).unwrap();
    assert_eq!(files[&b"/root/.simplex/db"[..]].len(), 10);
    let far = [Step::Write { path: b"/f".to_vec(), offset: 1 << 20, bytes: vec![1] }];
    assert_eq!(apply(&mut files, &far, 1 << 20), Err(Refused::Steps), "past the room");
    let big = [Step::Size { path: b"/f".to_vec(), size: (1 << 20) + 1 }];
    assert_eq!(apply(&mut files, &big, 1 << 20), Err(Refused::Steps));
    let wrap = [Step::Write { path: b"/f".to_vec(), offset: u64::MAX, bytes: vec![1] }];
    assert_eq!(apply(&mut files, &wrap, u64::MAX), Err(Refused::Steps));
}

/// The number in a record's head is the one it was sealed at: a head
/// written over with another number is refused, though the place opened
/// at is the sealed one.
#[test]
fn a_record_whose_head_names_another_number_is_refused() {
    let plain = encode(&steps()).unwrap();
    let p = at(DELTA, 7, [5; 32]);
    let mut sealed = seal(&KEY, &[1; NONCE], &p, &plain).unwrap();
    sealed[4..12].copy_from_slice(&8u64.to_le_bytes());
    assert_eq!(seq_of(&sealed), Some(8));
    assert_eq!(open(&KEY, &p, &sealed), Err(Refused::Sealed));
}

#[test]
fn a_rename_of_a_file_that_is_not_there_is_refused() {
    let mut files = Files::new();
    files.insert(b"/a".to_vec(), vec![1]);
    let gone = [Step::Rename { path: b"/none".to_vec(), to: b"/a".to_vec() }];
    assert_eq!(apply(&mut files, &gone, 1 << 20), Err(Refused::Steps));
    assert_eq!(files[&b"/a"[..]], vec![1], "what was there stays");
}
