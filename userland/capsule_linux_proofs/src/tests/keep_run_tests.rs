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

//! The run role's side of a kept home (capsule_linux/src/linux/keep/
//! dirty.rs, keeper.rs): what changed goes in the delta of its own fsync,
//! removes and renames with the next fsync of anything, every delta is
//! sealed with a nonce of its own, and an fsync is answered only once the
//! delta is on the disk. The records it makes, opened and taken in order
//! over an empty home, give the home the program wrote.

use std::collections::BTreeMap;

use crate::linux::keep::dirty::Dirty;
use crate::linux::keep::keeper::{kept_state, Keep, Keeper, Unkept, NEAR, ROOM};
use crate::linux::keep::record::{apply, decode, hash, open, Files, Place, Step, FIRST, NONCE};
use crate::linux::keep::rule::{Stand, DELTAS_MAX};
use crate::linux::keep::wire::{DELTA, SNAPSHOT};

const KEY: [u8; 32] = [0x24; 32];
const HOME: [u8; 8] = [9; 8];

/// A keep role and disk in memory: records by kind and number.
#[derive(Default)]
struct Disk {
    records: BTreeMap<(u8, u64), Vec<u8>>,
    /// The next put is refused, or taken with its answer lost.
    refuse: bool,
    lose_answer: bool,
    dropped: Vec<(u8, u64)>,
}

impl Keep for Disk {
    fn put(&mut self, kind: u8, seq: u64, sealed: &[u8]) -> bool {
        if std::mem::take(&mut self.refuse) {
            return false;
        }
        self.records.insert((kind, seq), sealed.to_vec());
        !std::mem::take(&mut self.lose_answer)
    }
    fn there(&mut self, kind: u8, seq: u64) -> Option<[u8; 32]> {
        self.records.get(&(kind, seq)).map(|r| hash(r))
    }
    fn drop(&mut self, kind: u8, seq: u64) {
        self.records.remove(&(kind, seq));
        self.dropped.push((kind, seq));
    }
}

fn nonces() -> impl FnMut() -> [u8; NONCE] {
    let mut n = 0u8;
    move || {
        n = n.wrapping_add(1);
        [n; NONCE]
    }
}

/// The home the records on `disk` make: the newer snapshot, then each delta
/// after it in order, each opened at its place in the chain.
fn replay(disk: &Disk) -> Files {
    let (mut files, mut prev) = (Files::new(), FIRST);
    let snap = disk.records.keys().filter(|(k, _)| *k == SNAPSHOT).map(|(_, s)| *s).max();
    let mut seq = snap.unwrap_or(0);
    if let Some(s) = snap {
        let r = &disk.records[&(SNAPSHOT, s)];
        let plain =
            open(&KEY, &Place { home: HOME, kind: SNAPSHOT, seq: s, prev: FIRST }, r).unwrap();
        apply(&mut files, &decode(&plain).unwrap(), 1 << 30).unwrap();
        prev = hash(r);
    }
    while let Some(r) = disk.records.get(&(DELTA, seq + 1)) {
        seq += 1;
        let plain = open(&KEY, &Place { home: HOME, kind: DELTA, seq, prev }, r).unwrap();
        apply(&mut files, &decode(&plain).unwrap(), 1 << 30).unwrap();
        prev = hash(r);
    }
    files
}

#[test]
fn a_write_goes_in_its_own_fsync_and_names_with_the_next() {
    let mut d = Dirty::default();
    d.wrote(b"/a", 10, 5);
    d.wrote(b"/a", 12, 10);
    d.wrote(b"/a", 0, 2);
    d.wrote(b"/b", 0, 3);
    d.removed(b"/old");
    let data = vec![1u8; 30];
    let steps = d.steps(Some(b"/a"), &data);
    assert_eq!(steps[0], Step::Remove { path: b"/old".to_vec() }, "names first");
    assert_eq!(steps[1], Step::Write { path: b"/a".to_vec(), offset: 0, bytes: vec![1; 2] });
    assert_eq!(steps[2], Step::Write { path: b"/a".to_vec(), offset: 10, bytes: vec![1; 12] });
    assert_eq!(steps.len(), 3, "ranges merged, /b not in it");
    d.done(Some(b"/a"));
    assert!(!d.is_clean(), "/b waits for its own fsync");
    assert_eq!(d.steps(Some(b"/a"), &data), vec![]);
    assert_eq!(d.steps(None, &[]), vec![], "the remove is taken");
    d.done(Some(b"/b"));
    assert!(d.is_clean());
}

#[test]
fn a_cut_or_a_grown_file_carries_its_length() {
    let mut d = Dirty::default();
    d.wrote(b"/a", 0, 100);
    d.sized(b"/a", 40);
    let steps = d.steps(Some(b"/a"), &[7u8; 40]);
    assert_eq!(steps[0], Step::Size { path: b"/a".to_vec(), size: 40 });
    assert_eq!(steps[1], Step::Write { path: b"/a".to_vec(), offset: 0, bytes: vec![7; 40] });
    let mut g = Dirty::default();
    g.wrote(b"/g", 50, 10);
    let steps = g.steps(Some(b"/g"), &[3u8; 60]);
    assert_eq!(steps[0], Step::Size { path: b"/g".to_vec(), size: 60 }, "a write that grew it");
}

/// A file written and then removed sends only the remove: its writes go
/// with it, and the next folder fsync leaves nothing to keep.
#[test]
fn a_removed_file_takes_its_writes_with_it() {
    let mut d = Dirty::default();
    d.wrote(b"/j", 0, 8);
    d.removed(b"/j");
    assert_eq!(d.steps(Some(b"/j"), &[1u8; 8]), vec![Step::Remove { path: b"/j".to_vec() }]);
    d.done(None);
    assert!(d.is_clean());
}

/// After a cut, the bytes past it are not sent again when the file grows.
#[test]
fn a_cut_drops_what_was_written_past_it() {
    let mut d = Dirty::default();
    d.wrote(b"/a", 0, 100);
    d.sized(b"/a", 40);
    d.wrote(b"/a", 90, 5);
    let steps = d.steps(Some(b"/a"), &[7u8; 95]);
    assert_eq!(steps[1], Step::Write { path: b"/a".to_vec(), offset: 0, bytes: vec![7; 40] });
    assert_eq!(steps[2], Step::Write { path: b"/a".to_vec(), offset: 90, bytes: vec![7; 5] });
    assert_eq!(steps.len(), 3);
}

#[test]
fn a_rename_takes_its_changes_and_replaces_what_was_there() {
    let mut d = Dirty::default();
    d.wrote(b"/tmp-db", 0, 4);
    d.wrote(b"/db", 0, 9);
    d.renamed(b"/tmp-db", b"/db");
    let steps = d.steps(Some(b"/db"), &[5u8; 4]);
    assert_eq!(steps[0], Step::Rename { path: b"/tmp-db".to_vec(), to: b"/db".to_vec() });
    assert_eq!(steps[2], Step::Write { path: b"/db".to_vec(), offset: 0, bytes: vec![5; 4] });
    assert_eq!(d.steps(Some(b"/tmp-db"), &[]).len(), 1, "only the rename");
}

#[test]
fn scattered_writes_are_sent_as_the_span_that_holds_them() {
    let mut d = Dirty::default();
    (0..2000u64).for_each(|i| d.wrote(b"/f", i * 10, 1));
    let data = vec![1u8; 20_000];
    let steps = d.steps(Some(b"/f"), &data);
    let writes: Vec<(u64, usize)> = steps
        .iter()
        .filter_map(|s| match s {
            Step::Write { offset, bytes, .. } => Some((*offset, bytes.len())),
            _ => None,
        })
        .collect();
    assert!(writes.len() <= 513, "{} ranges", writes.len());
    for i in 0..2000u64 {
        let at = i * 10;
        assert!(writes.iter().any(|&(o, n)| o <= at && at < o + n as u64), "byte {at} not sent");
    }
}

/// What the program wrote, fsync by fsync, comes back whole from the disk.
#[test]
fn the_deltas_on_the_disk_give_back_the_home() {
    let (mut k, mut disk, mut n) = (keeper(), Disk::default(), nonces());
    k.snapshot(&Files::new(), &mut n, &mut disk).unwrap();
    let mut home = Files::new();
    for round in 0..20u8 {
        let path = if round % 3 == 0 { b"/root/db-journal".to_vec() } else { b"/root/db".to_vec() };
        let f = home.entry(path.clone()).or_default();
        let at = (round as usize * 37) % 200;
        if f.len() < at + 10 {
            f.resize(at + 10, 0);
        }
        f[at..at + 10].copy_from_slice(&[round; 10]);
        k.dirty.wrote(&path, at as u64, 10);
        k.sync(Some(&path), &home[&path], &mut n, &mut disk).unwrap();
        if round % 3 == 0 {
            home.remove(&path);
            k.dirty.removed(&path);
        }
    }
    k.sync(None, &[], &mut n, &mut disk).unwrap();
    assert_eq!(replay(&disk), home);
    let nonces: std::collections::BTreeSet<_> =
        disk.records.values().map(|r| r[12..24].to_vec()).collect();
    assert_eq!(nonces.len(), disk.records.len(), "a nonce for each record");
}

fn keeper() -> Keeper {
    Keeper::new(HOME, KEY, Stand::default(), FIRST, 0)
}

#[test]
fn an_fsync_the_keep_role_refused_stays_to_be_kept() {
    let (mut k, mut disk, mut n) = (keeper(), Disk::default(), nonces());
    k.snapshot(&Files::new(), &mut n, &mut disk).unwrap();
    k.dirty.wrote(b"/a", 0, 3);
    disk.refuse = true;
    assert_eq!(k.sync(Some(b"/a"), b"abc", &mut n, &mut disk), Err(Unkept::Disk));
    assert_eq!(k.stand().last, Some(1), "no number used");
    k.sync(Some(b"/a"), b"abc", &mut n, &mut disk).unwrap();
    assert_eq!(replay(&disk)[&b"/a"[..]], b"abc", "what was refused was kept on the next");
}

#[test]
fn a_put_whose_answer_was_lost_is_found_on_the_disk() {
    let (mut k, mut disk, mut n) = (keeper(), Disk::default(), nonces());
    k.snapshot(&Files::new(), &mut n, &mut disk).unwrap();
    k.dirty.wrote(b"/a", 0, 3);
    disk.lose_answer = true;
    k.sync(Some(b"/a"), b"abc", &mut n, &mut disk).unwrap();
    assert_eq!(k.stand().last, Some(2));
    k.dirty.wrote(b"/a", 3, 1);
    k.sync(Some(b"/a"), b"abcd", &mut n, &mut disk).unwrap();
    assert_eq!(k.stand().last, Some(3), "the next number, not the same again");
    assert_eq!(replay(&disk)[&b"/a"[..]], b"abcd");
}

#[test]
fn a_record_it_did_not_make_stops_the_keeper() {
    let (mut k, mut disk, mut n) = (keeper(), Disk::default(), nonces());
    k.snapshot(&Files::new(), &mut n, &mut disk).unwrap();
    disk.records.insert((DELTA, 2), b"someone else's".to_vec());
    disk.refuse = true;
    k.dirty.wrote(b"/a", 0, 1);
    assert_eq!(k.sync(Some(b"/a"), b"x", &mut n, &mut disk), Err(Unkept::Disk));
    assert_eq!(k.sync(Some(b"/a"), b"x", &mut n, &mut disk), Err(Unkept::Disk), "for good");
    assert_eq!(disk.records[&(DELTA, 2)], b"someone else's", "not written over");
}

#[test]
fn a_snapshot_takes_up_the_records_before_it() {
    let (mut k, mut disk, mut n) = (keeper(), Disk::default(), nonces());
    k.snapshot(&Files::new(), &mut n, &mut disk).unwrap();
    for i in 0..3u64 {
        k.dirty.wrote(b"/a", i, 1);
        k.sync(Some(b"/a"), &vec![1u8; i as usize + 1], &mut n, &mut disk).unwrap();
    }
    let home = replay(&disk);
    k.snapshot(&home, &mut n, &mut disk).unwrap();
    assert_eq!(k.stand(), Stand { snapshot: Some(6), last: Some(6) });
    assert_eq!(disk.dropped, vec![(DELTA, 2), (DELTA, 3), (DELTA, 4), (SNAPSHOT, 1)]);
    assert_eq!(replay(&disk), home);
    assert!(!k.full());
}

#[test]
fn a_full_home_asks_for_a_snapshot() {
    let k = Keeper::new(HOME, KEY, Stand { snapshot: Some(1), last: Some(1) }, FIRST, DELTAS_MAX);
    assert!(k.full());
}

/// A home with nothing new since its snapshot has nothing for a save now
/// to put on the disk; a write, or a delta after it, does.
#[test]
fn a_home_is_settled_only_as_its_last_snapshot_left_it() {
    let mut disk = Disk::default();
    let mut k = keeper();
    assert!(!k.settled(), "no snapshot yet");
    k.snapshot(&Files::new(), &mut nonces(), &mut disk).unwrap();
    assert!(k.settled());
    k.dirty.wrote(b"/root/a", 0, 1);
    assert!(!k.settled(), "a write not yet synced");
    k.sync(Some(b"/root/a"), b"x", &mut nonces(), &mut disk).unwrap();
    assert!(!k.settled(), "a delta after the snapshot");
    let mut files = Files::new();
    files.insert(b"/root/a".to_vec(), b"x".to_vec());
    k.snapshot(&files, &mut nonces(), &mut disk).unwrap();
    assert!(k.settled());
}

/// The keeper follows each file's length through what it keeps: a write
/// past the end grows it, a size sets it, a remove takes it, a rename
/// moves it, and a snapshot is the whole of it.
#[test]
fn the_size_of_a_home_follows_what_is_kept() {
    let mut disk = Disk::default();
    let mut k = keeper();
    k.dirty.wrote(b"/root/a", 0, 10);
    k.sync(Some(b"/root/a"), &[1u8; 10], &mut nonces(), &mut disk).unwrap();
    assert_eq!(k.used(), 10);
    k.dirty.wrote(b"/root/a", 0, 2);
    k.sync(Some(b"/root/a"), &[1u8; 10], &mut nonces(), &mut disk).unwrap();
    assert_eq!(k.used(), 10, "a write inside the file grows nothing");
    k.dirty.wrote(b"/root/b", 5, 5);
    k.sync(Some(b"/root/b"), &[2u8; 10], &mut nonces(), &mut disk).unwrap();
    assert_eq!(k.used(), 20);
    k.dirty.sized(b"/root/a", 4);
    k.sync(Some(b"/root/a"), &[1u8; 4], &mut nonces(), &mut disk).unwrap();
    assert_eq!(k.used(), 14);
    k.dirty.renamed(b"/root/b", b"/root/c");
    k.dirty.removed(b"/root/a");
    k.sync(None, &[], &mut nonces(), &mut disk).unwrap();
    assert_eq!(k.used(), 10);
    k.dirty.removed(b"/root/c");
    k.sync(None, &[], &mut nonces(), &mut disk).unwrap();
    assert_eq!(k.used(), 0, "the renamed file is the one taken");
    let mut files = Files::new();
    files.insert(b"/root/c".to_vec(), vec![3; 3]);
    k.snapshot(&files, &mut nonces(), &mut disk).unwrap();
    assert_eq!(k.used(), 3);
}

/// Past four fifths of its room a home is near it; a write that would take
/// it past its room is refused and stays to be kept, and what fits is kept.
#[test]
fn a_home_takes_nothing_past_its_room_and_is_said_near_it() {
    let mut disk = Disk::default();
    let mut k = keeper();
    k.sized_as([(&b"/root/big"[..], NEAR - 1)]);
    assert!(!k.near());
    k.dirty.wrote(b"/root/a", 0, 1);
    k.sync(Some(b"/root/a"), b"x", &mut nonces(), &mut disk).unwrap();
    assert!(k.near());
    k.sized_as([(&b"/root/big"[..], ROOM - 1)]);
    k.dirty.wrote(b"/root/b", 0, 2);
    let before = disk.records.len();
    assert_eq!(k.sync(Some(b"/root/b"), b"yz", &mut nonces(), &mut disk), Err(Unkept::Room));
    assert_eq!(disk.records.len(), before, "nothing put");
    assert!(!k.dirty.is_clean(), "it stays to be kept");
    assert_eq!(k.used(), ROOM - 1);
    k.dirty = Dirty::default();
    k.dirty.wrote(b"/root/c", 0, 1);
    assert_eq!(k.sync(Some(b"/root/c"), b"z", &mut nonces(), &mut disk), Ok(()), "what fits");
    assert_eq!(k.used(), ROOM);
    let mut files = Files::new();
    files.insert(b"/root/small".to_vec(), vec![0; 10]);
    assert_eq!(k.snapshot(&files, &mut nonces(), &mut disk), Ok(()), "a snapshot is the whole");
    assert_eq!(k.used(), 10);
}

#[test]
fn the_window_is_told_a_home_is_near_its_room_once_saved() {
    use nonos_serve_wire::boxed::*;
    assert_eq!(kept_state(None, SAVED_DONE), [KEPT_LIVE, SAVED_DONE]);
    assert_eq!(kept_state(Some(false), SAVED_DONE), [KEPT_KEPT, SAVED_DONE]);
    assert_eq!(kept_state(Some(true), SAVED_DONE), [KEPT_KEPT, SAVED_NEAR_FULL]);
    assert_eq!(kept_state(Some(true), SAVED_UNFINISHED), [KEPT_KEPT, SAVED_UNFINISHED]);
    assert_eq!(kept_state(Some(true), SAVED_NOT_YET), [KEPT_KEPT, SAVED_NOT_YET]);
}

/// The key goes when its program stops: wiped, and nothing more is kept
/// under it.
#[test]
fn a_stopped_keeper_wipes_its_key_and_keeps_nothing_more() {
    let mut disk = Disk::default();
    let mut k = keeper();
    assert!(!k.key_wiped());
    k.wipe_key();
    assert!(k.key_wiped());
    k.dirty.wrote(b"/root/a", 0, 1);
    assert_eq!(k.sync(Some(b"/root/a"), b"x", &mut nonces(), &mut disk), Err(Unkept::Disk));
    assert_eq!(k.snapshot(&Files::new(), &mut nonces(), &mut disk), Err(Unkept::Disk));
    assert!(disk.records.is_empty());
}
