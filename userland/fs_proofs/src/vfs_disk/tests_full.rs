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

//! A full store: every descriptor taken, or the bytes a boot loads all spent.
//! A keep it has no room for is refused before a sector is written, every
//! file already kept still loads, and a removal makes the room again.

use nonos_disk_map::{MAX_ENTRIES, MAX_TOTAL_BYTES, STORE_BASE_LBA, TOC_SPAN};
use nonos_libc::disk;

use super::blk::error::BlkError;
use super::blk::store_remove::remove;
use super::blk::store_write::append;
use super::fixture::{bytes, image, install, refs, set_len, Layout};
use super::run::{digests, load_counting};

fn loads_as(want: &[(String, Vec<u8>)]) {
    let (got, refused) = load_counting().expect("the store loads");
    let mut got = digests(&got);
    let mut want = digests(want);
    got.sort();
    want.sort();
    assert_eq!((got, refused), (want, 0));
}

fn table() -> Vec<u8> {
    disk::get(STORE_BASE_LBA, TOC_SPAN / 512)
}

#[test]
fn a_keep_past_a_full_table_writes_nothing_and_a_removal_makes_room() {
    let mut files: Vec<_> =
        (0..MAX_ENTRIES).map(|i| (format!("/kept/{i}"), bytes(i as u8, 1 + i % 40))).collect();
    install(&image(&refs(&files), Layout::Installer));
    loads_as(&files);
    let before = table();
    assert_eq!(append("/kept/one-more", b"x"), Err(BlkError::NoSpace));
    assert_eq!(disk::landed(), 0, "a refused keep writes no sector");
    assert_eq!(table(), before);
    loads_as(&files);

    let fresh = bytes(200, files[7].1.len());
    assert_eq!(append(&files[7].0, &fresh), Ok(()), "a full table still takes new bytes");
    files[7].1 = fresh;
    loads_as(&files);

    assert_eq!(remove("/kept/3"), Ok(()));
    files.retain(|f| f.0 != "/kept/3");
    assert_eq!(append("/kept/one-more", b"x"), Ok(()));
    files.push((String::from("/kept/one-more"), b"x".to_vec()));
    loads_as(&files);
}

/*
 * One descriptor claims all but `left` bytes of what a boot loads. Its
 * payload is never read: a keep judges the room from the table alone.
 */
fn nearly_full(left: u64) -> Vec<u8> {
    let mut img = image(&[("/kept/big", b"")], Layout::Installer);
    set_len(&mut img, 0, MAX_TOTAL_BYTES - left);
    img
}

#[test]
fn a_keep_past_the_byte_budget_writes_nothing() {
    install(&nearly_full(1000));
    let before = table();
    assert_eq!(append("/kept/x", &bytes(1, 1001)), Err(BlkError::NoSpace));
    assert_eq!(disk::landed(), 0, "a refused keep writes no sector");
    assert_eq!(table(), before);
    assert_eq!(append("/kept/x", &bytes(1, 1000)), Ok(()), "the last byte of room still fits");
    disk::reset_landed();
    assert_eq!(append("/kept/y", b"z"), Err(BlkError::NoSpace));
    assert_eq!(disk::landed(), 0);
}

/*
 * New bytes of the same length go to a free extent and the old extent is
 * zeroed once nothing names it, so what a boot loads does not grow: a store
 * at its budget still takes a file kept again.
 */
#[test]
fn a_store_at_its_byte_budget_still_takes_a_file_kept_again() {
    install(&nearly_full(1000));
    assert_eq!(append("/kept/x", &bytes(1, 1000)), Ok(()));
    assert_eq!(append("/kept/x", &bytes(2, 1000)), Ok(()));
}

#[test]
fn a_store_at_its_byte_budget_takes_a_keep_once_a_removal_frees_room() {
    install(&nearly_full(1000));
    assert_eq!(append("/kept/x", &bytes(1, 1000)), Ok(()));
    assert_eq!(append("/kept/y", &bytes(2, 500)), Err(BlkError::NoSpace));
    assert_eq!(remove("/kept/x"), Ok(()));
    assert_eq!(append("/kept/y", &bytes(2, 500)), Ok(()));
}
