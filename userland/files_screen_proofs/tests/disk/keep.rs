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

//! Keeping files by hand from Files: what the person keeps is there after a
//! power off and nothing else is, a file another program made is kept too,
//! a file kept and saved again is kept again whole, a full disk keeps the
//! copy kept before, a start that keeps nothing says so, and a kept copy
//! taken off the disk is gone at the next start.

use std::collections::BTreeMap;

use files_screen_proofs::fm::keep::{
    forget_on, keep_on, kept_map, part_of, sign, Sign, FORGOT, KEEP_FULL, KEPT, NOTHING, SHUT,
};
use nonos_app_skeleton::clients::vfs::KeptAs;

use super::fake::FakeDisk;

const NOTES: &str = "/home/nonos/notes.txt";

fn home() -> FakeDisk {
    FakeDisk::new(1 << 20).folder("/home").folder("/home/nonos")
}

fn file(path: &str) -> Vec<(String, bool)> {
    vec![(String::from(path), false)]
}

#[test]
fn a_file_kept_by_hand_is_there_after_a_power_off_and_one_not_kept_is_gone() {
    let mut d = home().with(NOTES, b"remember the backup").with("/home/nonos/scratch", b"x");
    assert_eq!(keep_on(&mut d, true, &file(NOTES)), KEPT);
    d.power_off_and_start();
    assert_eq!(d.bytes(NOTES), Some(&b"remember the backup"[..]));
    assert!(!d.has("/home/nonos/scratch"), "never kept, so gone");
}

#[test]
fn nothing_is_kept_without_the_person_asking() {
    let mut d = home().with(NOTES, b"not asked");
    d.power_off_and_start();
    assert!(!d.has(NOTES));
}

#[test]
fn a_file_another_program_made_is_made_files_own_and_kept_whole() {
    let mut d = home().theirs(NOTES, b"saved in the Editor");
    assert_eq!(keep_on(&mut d, true, &file(NOTES)), KEPT);
    assert!(!d.has(&String::from_utf8(part_of(NOTES.as_bytes())).unwrap()), "no part left");
    d.power_off_and_start();
    assert_eq!(d.bytes(NOTES), Some(&b"saved in the Editor"[..]));
}

#[test]
fn a_kept_file_saved_again_says_older_until_kept_again_and_then_holds_the_new_bytes() {
    let mut d = home().with(NOTES, b"first");
    assert_eq!(keep_on(&mut d, true, &file(NOTES)), KEPT);
    d.power_off_and_start();
    d.entries.insert(NOTES.into(), Some(b"second, longer than the first".to_vec()));
    let kept = kept_map(&mut d, "/home/nonos/");
    assert_eq!(sign(&kept, "notes.txt", false), Some(Sign::Older));
    assert_eq!(keep_on(&mut d, true, &file(NOTES)), KEPT, "after a start, nobody made it");
    let kept = kept_map(&mut d, "/home/nonos");
    assert_eq!(sign(&kept, "notes.txt", false), Some(Sign::Kept));
    d.power_off_and_start();
    assert_eq!(d.bytes(NOTES), Some(&b"second, longer than the first"[..]));
}

#[test]
fn a_full_disk_says_so_and_the_copy_kept_before_stands() {
    let mut d = home().with(NOTES, b"small");
    assert_eq!(keep_on(&mut d, true, &file(NOTES)), KEPT);
    d.record_room = 4;
    d.entries.insert(NOTES.into(), Some(vec![7; 64]));
    assert_eq!(keep_on(&mut d, true, &file(NOTES)), KEEP_FULL);
    d.power_off_and_start();
    assert_eq!(d.bytes(NOTES), Some(&b"small"[..]), "the old copy, whole");
}

#[test]
fn a_start_that_keeps_nothing_says_why_and_keeps_nothing() {
    let mut d = home().with(NOTES, b"on a live stick");
    assert_eq!(keep_on(&mut d, false, &file(NOTES)), SHUT);
    assert_eq!(forget_on(&mut d, false, &file(NOTES)), SHUT);
    assert!(d.records.is_empty());
    assert_eq!(keep_on(&mut d, true, &[]), NOTHING);
}

#[test]
fn a_kept_copy_removed_from_disk_is_gone_at_the_next_start() {
    let mut d = home().with(NOTES, b"keep then forget");
    assert_eq!(keep_on(&mut d, true, &file(NOTES)), KEPT);
    d.power_off_and_start();
    assert_eq!(forget_on(&mut d, true, &file(NOTES)), FORGOT, "made Files' own first");
    assert_eq!(d.bytes(NOTES), Some(&b"keep then forget"[..]), "still here until power off");
    d.power_off_and_start();
    assert!(!d.has(NOTES));
}

#[test]
fn a_folder_kept_keeps_every_file_below_it() {
    let mut d = home()
        .folder("/home/nonos/trip")
        .folder("/home/nonos/trip/day1")
        .with("/home/nonos/trip/plan.txt", b"plan")
        .theirs("/home/nonos/trip/day1/photo.jpg", b"jpeg");
    assert_eq!(keep_on(&mut d, true, &[(String::from("/home/nonos/trip/"), true)]), KEPT);
    d.power_off_and_start();
    assert_eq!(d.bytes("/home/nonos/trip/plan.txt"), Some(&b"plan"[..]));
    assert_eq!(d.bytes("/home/nonos/trip/day1/photo.jpg"), Some(&b"jpeg"[..]));
}

#[test]
fn every_file_has_a_sign_and_a_folder_has_none() {
    let mut kept = BTreeMap::new();
    kept.insert(String::from("a.txt"), KeptAs::Same);
    kept.insert(String::from("b.txt"), KeptAs::Older);
    assert_eq!(sign(&kept, "a.txt", false), Some(Sign::Kept));
    assert_eq!(sign(&kept, "b.txt", false), Some(Sign::Older));
    assert_eq!(sign(&kept, "c.txt", false), Some(Sign::Gone));
    assert_eq!(sign(&kept, "a.txt/", true), None);
    assert_eq!(Sign::Gone.words(), "gone at power off");
    assert_eq!(part_of(b"/home/nonos/a.txt"), b"/home/nonos/.a.txt.part".to_vec());
}
