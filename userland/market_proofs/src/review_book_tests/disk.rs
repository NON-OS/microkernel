// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The reviews file and the review key on a disk that fails at one step:
//! a write stopped anywhere leaves the old file or the new, never half; a
//! key that did not reach the disk is taken back; a kept key file that is
//! not 32 bytes is set aside whole, or nothing is written over it.

use crate::reviews_disk::{keep_key, read_key, read_whole, write, KeyFile};
use crate::reviews_files::{KEY, KEY_ASIDE, KEY_READ_MOST, PEERS};

use super::disk_fake::{Fake, Step};

const STEPS: [Step; 3] = [Step::Write, Step::Rename, Step::Persist];

#[test]
fn a_write_stopped_at_any_step_leaves_the_old_file_or_the_new() {
    for stop in STEPS {
        let mut d = Fake::with(PEERS.path, b"old reviews");
        d.fail = Some(stop);
        assert!(write(&mut d, PEERS.path, PEERS.side, b"new reviews").is_err(), "{stop:?}");
        let held = d.file(PEERS.path).expect("the file stays");
        assert!(held == b"old reviews" || held == b"new reviews", "{stop:?}: {held:?}");
        assert!(stop == Step::Persist || held == b"old reviews", "{stop:?}");
    }
    let mut d = Fake::with(PEERS.path, b"old reviews");
    assert_eq!(write(&mut d, PEERS.path, PEERS.side, b"new reviews"), Ok(()));
    assert_eq!(d.file(PEERS.path), Some(&b"new reviews"[..]));
    assert_eq!(d.file(PEERS.side), None);
    assert!(d.durable(PEERS.path));
}

#[test]
fn a_new_key_that_did_not_reach_the_disk_is_taken_back() {
    for stop in STEPS {
        let mut d = Fake::default();
        d.fail = Some(stop);
        assert!(keep_key(&mut d, &[7; 32]).is_err(), "{stop:?}");
        assert_eq!(d.file(KEY), None, "{stop:?}: a key the next boot may lack");
    }
    let mut d = Fake::default();
    assert_eq!(keep_key(&mut d, &[7; 32]), Ok(()));
    assert_eq!(read_key(&mut d), Some(KeyFile::Seed([7; 32])));
}

#[test]
fn a_kept_key_file_not_32_bytes_is_set_aside_before_a_new_key() {
    for bad in [&[1u8; 31][..], &[1; 33], &[9; KEY_READ_MOST]] {
        let mut d = Fake::with(KEY, bad);
        assert_eq!(read_key(&mut d), Some(KeyFile::SetAside), "{} bytes", bad.len());
        assert_eq!(d.file(KEY_ASIDE), Some(bad));
        assert_eq!(keep_key(&mut d, &[3; 32]), Ok(()));
        assert_eq!(d.file(KEY_ASIDE), Some(bad), "the bad file is kept");
    }
}

#[test]
fn a_bad_key_file_that_cannot_be_set_aside_is_never_written_over() {
    for stop in STEPS {
        let mut d = Fake::with(KEY, &[1; 31]);
        d.fail = Some(stop);
        assert_eq!(read_key(&mut d), None, "{stop:?}: asked again");
        assert_eq!(d.file(KEY), Some(&[1u8; 31][..]), "{stop:?}");
    }
}

#[test]
fn a_disk_that_cannot_say_asks_again_and_an_absent_file_reads_empty() {
    let mut d = Fake::default();
    assert_eq!(read_key(&mut d), Some(KeyFile::Absent));
    assert_eq!(read_whole(&mut d, PEERS.path, PEERS.max), Some(Vec::new()));
    d.blind = true;
    assert_eq!(read_key(&mut d), None);
    assert_eq!(read_whole(&mut d, PEERS.path, PEERS.max), None);
}

#[test]
fn a_file_longer_than_its_cap_is_read_one_byte_over_never_cut() {
    let mut d = Fake::with(PEERS.path, &[5; 64]);
    assert_eq!(read_whole(&mut d, PEERS.path, 10).map(|r| r.len()), Some(11));
    assert_eq!(read_whole(&mut d, PEERS.path, 64).map(|r| r.len()), Some(64));
}
