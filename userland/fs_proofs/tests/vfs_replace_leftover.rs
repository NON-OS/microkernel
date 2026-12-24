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

//! A replacement whose old extent cannot be zeroed once the table names the
//! new bytes is done: it answers success, the new bytes load, and the next
//! store write zeroes the old extent (`capsule_vfs/src/blk/store_leftover.rs`).
//! Its own binary: the note is the capsule's, one for the whole process.

use fs_proofs::vfs_blk::load::{Load, Step};
use fs_proofs::vfs_blk::store_leftover::sweep;
use fs_proofs::vfs_blk::store_toc::TocEntry;
use fs_proofs::vfs_blk::store_write::append;
use nonos_disk_map::{digest16, STORE_BASE_LBA, TOC_SPAN};
use nonos_libc::disk;

const BASE: u64 = STORE_BASE_LBA * 512;
const NAME: &str = "/nonos/setup/answers";

fn start(old: &[u8]) -> u64 {
    let mut img = vec![0u8; TOC_SPAN];
    img[..8].copy_from_slice(b"NONOSTR1");
    img[8..12].copy_from_slice(&1u32.to_le_bytes());
    img[12..16].copy_from_slice(&1u32.to_le_bytes());
    let offset = BASE + img.len() as u64;
    img[32..32 + NAME.len()].copy_from_slice(NAME.as_bytes());
    img[128..136].copy_from_slice(&offset.to_le_bytes());
    img[136..144].copy_from_slice(&(old.len() as u64).to_le_bytes());
    img[144..160].copy_from_slice(&digest16(old));
    img.extend_from_slice(old);
    img.resize(img.len().div_ceil(512) * 512, 0);
    disk::reset();
    disk::put(STORE_BASE_LBA, &img);
    offset
}

/// The extents noted, counted by a sweep that zeroes none of them.
fn pending() -> usize {
    let seen = std::cell::Cell::new(0);
    sweep(&[], &|_, _| {
        seen.set(seen.get() + 1);
        false
    });
    seen.get()
}

fn loaded() -> Vec<(String, Vec<u8>)> {
    let mut load = Load::begin().expect("the store opens");
    loop {
        match load.step_for(8) {
            Step::More => {}
            Step::Done(files, refused) => {
                assert_eq!(refused, 0);
                return files.into_iter().map(|e| (e.name, e.data)).collect();
            }
            Step::Failed(e) => panic!("{e:?}"),
        }
    }
}

#[test]
fn a_replacement_whose_zeroing_fails_is_done_and_zeroed_by_the_next_write() {
    let (old, new) = (vec![0x11u8; 700], vec![0x22u8; 700]);
    start(&old);
    assert_eq!(append(NAME, &new), Ok(()));
    let calls = disk::write_calls();

    let at = start(&old);
    disk::refuse_writes_after(calls - 1);
    assert_eq!(append(NAME, &new), Ok(()), "the zeroing failed after the commit");
    assert_eq!(loaded(), vec![(String::from(NAME), new.clone())]);
    assert_eq!(pending(), 1);
    assert_eq!(&disk::get(at / 512, 2)[..700], &old[..], "the old bytes are still there");

    disk::refuse_writes_after(usize::MAX);
    assert_eq!(append("/kept/z", b"z"), Ok(()));
    assert_eq!(pending(), 0);
    // Zeroed, then free for the next entry, which may land there.
    assert!(!disk::get(at / 512, 2).contains(&0x11), "the next write zeroed the old bytes");
    let names: Vec<String> = loaded().into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, [NAME, "/kept/z"]);

    // An extent an entry has come to hold is let go, never zeroed.
    fs_proofs::vfs_blk::store_leftover::record(at, 700);
    let held = TocEntry { name: "/x".into(), offset: at, len: 512, digest: [0; 16], slot: 0 };
    sweep(&[held], &|_, _| panic!("zeroed an extent an entry holds"));
    assert_eq!(pending(), 0);
}
