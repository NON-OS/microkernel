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

#![cfg(test)]
//! Saving a download, each way it can go, against a folder kept as the
//! file server keeps one: a write is whole or leaves nothing, a file can be
//! kept past the boot or not, and another writer can take a name first. A
//! save under a taken name takes the next free one and touches no other
//! file; one the disk has no room for, or refuses, or cannot keep, leaves
//! no file of it and says why in plain words; and nothing is written while
//! the file server is away.

use std::collections::BTreeMap;

use crate::browser::shell::dl_words::{cause, next, DISK_FULL, OFFLINE};
use crate::browser::shell::save_dl::{save_in, Folder, ALL_TAKEN, TRIES};
use crate::browser::shell::types::Kept;
use nonos_app_skeleton::clients::vfs::{NO_SPACE, READ_ONLY};

#[derive(Default)]
struct Fake {
    files: BTreeMap<String, Vec<u8>>,
    /// Bytes the disk has left.
    room: usize,
    /// Why the folder is not there, when it is not.
    away: Option<&'static str>,
    /// Why a write is refused whatever its size.
    refuse: Option<&'static str>,
    /// Why keeping a file past the boot is refused.
    keep: Option<&'static str>,
    /// Writes another writer wins, taking the name just before.
    raced: usize,
    writes: usize,
}

impl Fake {
    fn with(room: usize, files: &[&str]) -> Fake {
        let files = files.iter().map(|n| (n.to_string(), b"theirs".to_vec())).collect();
        Fake { files, room, ..Fake::default() }
    }
}

impl Folder for Fake {
    fn ready(&mut self) -> Result<(), &'static str> {
        self.away.map_or(Ok(()), Err)
    }

    fn names(&mut self) -> Result<Vec<String>, &'static str> {
        Ok(self.files.keys().cloned().collect())
    }

    fn write_new(&mut self, name: &str, body: &[u8]) -> Result<bool, &'static str> {
        self.writes += 1;
        if self.raced > 0 {
            self.raced -= 1;
            self.files.insert(name.to_string(), b"another writer's".to_vec());
            return Ok(false);
        }
        if self.files.contains_key(name) {
            return Ok(false);
        }
        if let Some(why) = self.refuse {
            return Err(why);
        }
        /* Whole or nothing, as the client's write_new: a write that runs
         * out of room part way takes back what it made. */
        if body.len() > self.room {
            return Err(NO_SPACE);
        }
        self.room -= body.len();
        self.files.insert(name.to_string(), body.to_vec());
        Ok(true)
    }

    fn keep(&mut self, _: &str) -> Result<(), &'static str> {
        self.keep.map_or(Ok(()), Err)
    }

    fn remove(&mut self, name: &str) {
        if let Some(body) = self.files.remove(name) {
            self.room += body.len();
        }
    }
}

const BODY: &[u8] = b"the file the person asked for";

fn theirs(f: &Fake) -> Vec<(&str, &[u8])> {
    f.files
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice()))
        .filter(|(_, b)| *b == b"theirs")
        .collect()
}

#[test]
fn a_download_is_saved_whole_under_its_name_and_kept() {
    let mut f = Fake::with(1 << 20, &[]);
    assert_eq!(save_in(&mut f, "report.pdf", BODY), Ok(("report.pdf".into(), Kept::Disk)));
    assert_eq!(f.files["report.pdf"], BODY);
}

#[test]
fn a_name_taken_takes_the_first_free_one_and_touches_no_other_file() {
    let mut f = Fake::with(1 << 20, &["report.pdf", "report (2).pdf"]);
    assert_eq!(save_in(&mut f, "report.pdf", BODY), Ok(("report (3).pdf".into(), Kept::Disk)));
    assert_eq!(theirs(&f).len(), 2, "both files already there, as they were");
    assert_eq!(f.files["report (3).pdf"], BODY);
}

#[test]
fn another_writer_taking_each_name_ends_in_plain_words_and_no_file() {
    let mut f = Fake::with(1 << 20, &[]);
    f.raced = TRIES;
    assert_eq!(save_in(&mut f, "a.zip", BODY), Err(ALL_TAKEN));
    assert_eq!(f.writes, TRIES, "a bounded number of tries");
    const { assert!(TRIES <= 8, "a few names, not a search of the folder") };
    assert!(f.files.values().all(|b| b != BODY), "no file of this download");
    assert_eq!(cause(ALL_TAKEN), "Every free name was taken");
    /* One taken, the next free: saved. */
    let mut f = Fake::with(1 << 20, &[]);
    f.raced = 1;
    assert_eq!(save_in(&mut f, "a.zip", BODY), Ok(("a (2).zip".into(), Kept::Disk)));
}

#[test]
fn a_disk_with_no_room_for_it_leaves_no_file_and_says_so() {
    let mut f = Fake::with(BODY.len() - 1, &["old.txt"]);
    assert_eq!(save_in(&mut f, "a.zip", BODY), Err(NO_SPACE));
    assert_eq!(f.files.len(), 1, "no part of it left");
    assert_eq!(cause(NO_SPACE), "The disk is full");
    assert_eq!(next(&cause(NO_SPACE)), "Free some space, then download it again");
}

#[test]
fn a_disk_with_no_room_to_keep_it_takes_the_copy_away() {
    let mut f = Fake::with(1 << 20, &[]);
    f.keep = Some(DISK_FULL);
    assert_eq!(save_in(&mut f, "a.zip", BODY), Err(DISK_FULL));
    assert!(f.files.is_empty(), "the copy in memory is taken away too");
    assert_eq!(f.room, 1 << 20);
}

#[test]
fn a_boot_that_keeps_nothing_saves_it_until_shutdown() {
    for why in ["operation failed", "not found", "drive removed"] {
        let mut f = Fake::with(1 << 20, &[]);
        f.keep = Some(why);
        assert_eq!(save_in(&mut f, "a.zip", BODY), Ok(("a.zip".into(), Kept::ThisBoot)), "{why}");
        assert_eq!(f.files["a.zip"], BODY);
    }
}

#[test]
fn a_folder_that_refuses_the_write_keeps_nothing_and_says_why() {
    for (why, said) in [
        (READ_ONLY, "The disk can only be read"),
        ("access denied", "The Downloads folder refused it"),
        ("drive removed", "The disk was taken out"),
        ("vfs short write", "The disk took only part of it"),
        ("input/output error", "The disk could not be written"),
    ] {
        let mut f = Fake::with(1 << 20, &[]);
        f.refuse = Some(why);
        assert_eq!(save_in(&mut f, "a.zip", BODY), Err(why));
        assert!(f.files.is_empty(), "{why}: nothing kept");
        assert_eq!(cause(why), said);
    }
}

#[test]
fn nothing_is_written_while_the_file_server_is_away() {
    let mut f = Fake::with(1 << 20, &[]);
    f.away = Some(OFFLINE);
    assert_eq!(save_in(&mut f, "a.zip", BODY), Err(OFFLINE));
    assert_eq!((f.writes, f.files.len()), (0, 0));
}
