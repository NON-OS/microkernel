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
//! What the review screen does with the consent to run what the machine
//! Keeping an answer when the file store answers late (keep/sure.rs). The
//! store here keeps for real: a persist that answers late has still kept
//! the file, as the vfs did on the boot where one late answer lost the
//! person's consent. Each case counts the writes, so nothing is written
//! twice blindly, and none says kept unless the disk holds the bytes.

use std::collections::HashMap;

use nonos_app_skeleton::clients::vfs::KeptAs;
use setup_screen_proofs::keep::sure::{
    parents, split, Disk, NoAnswer, Stand, Sure, BOUND_MS, GAP_MS,
};

const PATH: &[u8] = b"/nonos/consent/local.token";

#[derive(Default)]
struct Store {
    /// The files as the store holds them now, and whether this process owns each.
    now: HashMap<Vec<u8>, (Vec<u8>, bool)>,
    /// The files the disk keeps.
    disk: HashMap<Vec<u8>, Vec<u8>>,
    /// Persists that keep the file and then answer too late.
    late: u32,
    /// Writes that are done and then answer too late.
    write_lost: u32,
    /// No call is answered at all.
    deaf: bool,
    /// Every persist is refused and keeps nothing.
    refuse: bool,
    /// Writes that fail and write nothing.
    write_fails: u32,
    /// Every persist answers done and keeps nothing.
    lies: bool,
    writes: u32,
    persists: u32,
}

impl Store {
    /// A token an earlier boot kept: owned by nobody, on the disk.
    fn earlier(bytes: &[u8]) -> Store {
        let mut s = Store::default();
        s.now.insert(PATH.to_vec(), (bytes.to_vec(), false));
        s.disk.insert(PATH.to_vec(), bytes.to_vec());
        s
    }
}

impl Disk for Store {
    fn read(&mut self, path: &[u8]) -> Result<Vec<u8>, NoAnswer> {
        if self.deaf {
            return Err(NoAnswer);
        }
        self.now.get(path).map(|(b, _)| b.clone()).ok_or(NoAnswer)
    }
    fn kept(&mut self, dir: &[u8], name: &[u8]) -> Result<Option<KeptAs>, NoAnswer> {
        if self.deaf {
            return Err(NoAnswer);
        }
        let path = [dir, b"/", name].concat();
        Ok(self.disk.get(&path).map(|kept| match self.now.get(&path) {
            Some((b, _)) if b == kept => KeptAs::Same,
            _ => KeptAs::Older,
        }))
    }
    fn unlink(&mut self, path: &[u8]) -> Result<(), NoAnswer> {
        if self.deaf {
            return Err(NoAnswer);
        }
        self.now.remove(path).map(|_| ()).ok_or(NoAnswer)
    }
    fn mkdir(&mut self, _path: &[u8]) -> Result<(), NoAnswer> {
        if self.deaf {
            Err(NoAnswer)
        } else {
            Ok(())
        }
    }
    fn write(&mut self, path: &[u8], bytes: &[u8]) -> Result<(), NoAnswer> {
        if self.deaf {
            return Err(NoAnswer);
        }
        self.writes += 1;
        if self.write_fails > 0 {
            self.write_fails -= 1;
            return Err(NoAnswer);
        }
        self.now.insert(path.to_vec(), (bytes.to_vec(), true));
        if self.write_lost > 0 {
            self.write_lost -= 1;
            return Err(NoAnswer);
        }
        Ok(())
    }
    fn persist(&mut self, path: &[u8]) -> Result<(), NoAnswer> {
        if self.deaf {
            return Err(NoAnswer);
        }
        self.persists += 1;
        if self.refuse {
            return Err(NoAnswer);
        }
        if self.lies {
            return Ok(());
        }
        let Some((bytes, true)) = self.now.get(path).cloned() else { return Err(NoAnswer) };
        self.disk.insert(path.to_vec(), bytes);
        if self.late > 0 {
            self.late -= 1;
            return Err(NoAnswer);
        }
        Ok(())
    }
}

/// Rounds of a keep of `bytes` on `s` until it is decided, a clock that
/// moves only as the keep rests; the stand and the ms it took.
fn keep(s: &mut Store, bytes: &[u8]) -> (Stand, u64) {
    let mut sure = Sure::new(PATH, bytes, 0);
    let mut now = 0;
    for _ in 0..10_000 {
        match sure.step(s, now) {
            Stand::Going => now = sure.due().max(now + 1),
            stand => return (stand, now),
        }
    }
    panic!("the keep was never decided");
}

fn holds(s: &Store, bytes: &[u8]) -> bool {
    s.disk.get(PATH).map(Vec::as_slice) == Some(bytes)
}

#[test]
fn a_store_that_answers_is_kept_in_one_write_and_one_persist() {
    let mut s = Store::default();
    assert_eq!(keep(&mut s, &[7; 32]), (Stand::Kept, 0));
    assert_eq!((s.writes, s.persists), (1, 1));
    assert!(holds(&s, &[7; 32]));
}

#[test]
fn a_persist_answered_late_once_counts_as_kept_with_no_second_write() {
    let mut s = Store { late: 1, ..Store::default() };
    let (stand, took) = keep(&mut s, &[7; 32]);
    assert_eq!(stand, Stand::Kept);
    assert_eq!((s.writes, s.persists), (1, 1), "the late persist had kept it: nothing again");
    assert_eq!(took, GAP_MS, "known at the next round");
    assert!(holds(&s, &[7; 32]));
}

#[test]
fn a_persist_answered_late_twice_is_still_kept_and_written_once() {
    let mut s = Store { late: 2, ..Store::default() };
    assert_eq!(keep(&mut s, &[7; 32]).0, Stand::Kept);
    assert_eq!(s.writes, 1);
    assert!(holds(&s, &[7; 32]));
}

#[test]
fn a_write_whose_reply_is_lost_is_persisted_without_writing_it_again() {
    let mut s = Store { write_lost: 1, ..Store::default() };
    assert_eq!(keep(&mut s, &[7; 32]).0, Stand::Kept);
    assert_eq!(s.writes, 1, "the store holds the bytes this process wrote");
    assert!(holds(&s, &[7; 32]));
}

#[test]
fn a_store_that_never_answers_is_said_not_kept_at_the_bound() {
    let mut s = Store { deaf: true, ..Store::default() };
    let (stand, took) = keep(&mut s, &[7; 32]);
    assert_eq!(stand, Stand::NotKept);
    assert!((BOUND_MS..BOUND_MS + GAP_MS).contains(&took), "{took}");
    assert!(!holds(&s, &[7; 32]));
}

#[test]
fn an_earlier_token_is_replaced_and_never_taken_for_the_new_one() {
    let mut s = Store::earlier(&[3; 32]);
    assert_eq!(keep(&mut s, &[7; 32]).0, Stand::Kept);
    assert!(holds(&s, &[7; 32]));
    // Late too: the old bytes on the disk are no sign the new ones are.
    let mut s = Store { late: 3, ..Store::earlier(&[3; 32]) };
    assert_eq!(keep(&mut s, &[7; 32]).0, Stand::Kept);
    assert!(holds(&s, &[7; 32]));
    assert_eq!(s.writes, 1);
}

#[test]
fn a_withdrawal_answered_late_is_kept_as_zeros() {
    let mut s = Store { late: 1, ..Store::earlier(&[7; 32]) };
    assert_eq!(keep(&mut s, &[0; 32]).0, Stand::Kept);
    assert!(holds(&s, &[0; 32]), "the next boot restores nothing");
    let mut s = Store { deaf: true, ..Store::earlier(&[7; 32]) };
    assert_eq!(keep(&mut s, &[0; 32]).0, Stand::NotKept, "never kept when it is not");
}

#[test]
fn bytes_read_back_over_an_older_copy_on_the_disk_are_not_kept() {
    // The store holds the new bytes, but every persist is refused and the
    // disk keeps the old: a power off brings the old back, so no keep.
    let mut s = Store { refuse: true, ..Store::earlier(&[3; 32]) };
    s.now.insert(PATH.to_vec(), (vec![7; 32], false));
    assert_eq!(keep(&mut s, &[7; 32]).0, Stand::NotKept);
    assert!(holds(&s, &[3; 32]));
}

#[test]
fn the_path_splits_into_its_folder_and_name_and_its_folders_in_order() {
    assert_eq!(split(PATH), (&b"/nonos/consent"[..], &b"local.token"[..]));
    assert_eq!(split(b"/a"), (&b"/"[..], &b"a"[..]));
    let all: Vec<&[u8]> = parents(PATH).collect();
    assert_eq!(all, [&b"/nonos"[..], &b"/nonos/consent"[..]]);
}

#[test]
fn a_copy_held_for_the_installer_is_held_once_the_store_reads_it_back() {
    let held = |s: &mut Store| {
        let mut sure = Sure::held(PATH, &[9; 32], 0);
        let mut now = 0;
        for _ in 0..10_000 {
            match sure.step(s, now) {
                Stand::Going => now = sure.due().max(now + 1),
                stand => return stand,
            }
        }
        panic!("the hold was never decided");
    };
    let mut s = Store::default();
    assert_eq!(held(&mut s), Stand::Kept);
    assert_eq!((s.writes, s.persists), (1, 0), "held in the store, nothing kept on the disk");
    assert!(s.disk.is_empty());
    let mut s = Store { write_lost: 1, ..Store::default() };
    assert_eq!(held(&mut s), Stand::Kept);
    assert_eq!(s.writes, 1, "the write whose answer was lost had held it");
    let mut s = Store { deaf: true, ..Store::default() };
    assert_eq!(held(&mut s), Stand::NotKept);
}

#[test]
fn a_write_that_wrote_nothing_is_written_again_before_it_is_persisted() {
    let mut s = Store { write_fails: 1, ..Store::default() };
    assert_eq!(keep(&mut s, &[7; 32]).0, Stand::Kept);
    assert_eq!(s.writes, 2, "the store held nothing of the first");
    assert!(holds(&s, &[7; 32]));
}

#[test]
fn a_persist_that_says_done_and_keeps_nothing_is_never_kept() {
    let mut s = Store { lies: true, ..Store::default() };
    assert_eq!(keep(&mut s, &[7; 32]).0, Stand::NotKept);
    assert!(!holds(&s, &[7; 32]));
}
