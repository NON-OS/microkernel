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

//! Opening a kept home at its program's start (capsule_linux/src/linux/
//! keep/open.rs, key.rs): the newest snapshot and each delta after it give
//! back the home its program left, whatever restart came between two of
//! its writes, and a record missing, out of order, cut or not of this home
//! refuses the whole home. The key is kept beside the home once and given
//! back by the keyring.

use std::cell::Cell;
use std::collections::BTreeMap;

use crate::linux::keep::keeper::{Keep, Keeper};
use crate::linux::keep::key::{home_key, start_keeping, Forget, Ring, Unkeyed};
use crate::linux::keep::open::{open_home, standing, Disk, Opened, Unopened, PROBE};
use crate::linux::keep::record::{hash, Files, FIRST, NONCE};
use crate::linux::keep::rule::{Fault, Heads, Stand};
use crate::linux::keep::wire::{name, DELTA, KEY, SNAPSHOT};

const KEY_A: [u8; 32] = [0x31; 32];
const HOME: [u8; 8] = [4; 8];
const MOST: u64 = 1 << 20;

/// The data volume in memory, by name, as the keep role links files on it.
#[derive(Default)]
struct Shelf {
    files: BTreeMap<Vec<u8>, Vec<u8>>,
    /// The next put is refused; or taken with its answer lost.
    refuse: bool,
    lose_answer: bool,
    /// Every snapshot put is refused, and so is a forget.
    refuse_snapshot: bool,
    refuse_forget: bool,
    forgets: u32,
}

impl Keep for Shelf {
    fn put(&mut self, kind: u8, seq: u64, sealed: &[u8]) -> bool {
        let at = name(&HOME, kind, seq);
        // A name is linked once: a number used again is a lost record.
        assert!(!self.files.contains_key(&at) || kind == SNAPSHOT, "{kind} {seq} put twice");
        if std::mem::take(&mut self.refuse) || (kind == SNAPSHOT && self.refuse_snapshot) {
            return false;
        }
        self.files.insert(at, sealed.to_vec());
        !std::mem::take(&mut self.lose_answer)
    }
    fn there(&mut self, kind: u8, seq: u64) -> Option<[u8; 32]> {
        self.files.get(&name(&HOME, kind, seq)).map(|b| hash(b))
    }
    fn drop(&mut self, kind: u8, seq: u64) {
        self.files.remove(&name(&HOME, kind, seq));
    }
}

impl Forget for Shelf {
    fn forget(&mut self) -> bool {
        self.forgets += 1;
        let mine = name(&HOME, KEY, 0);
        let prefix = &mine[..mine.len() - 1];
        !self.refuse_forget && {
            self.files.retain(|at, _| !at.starts_with(prefix));
            true
        }
    }
}

impl Heads for Shelf {
    fn head(&mut self, name: &[u8], want: usize) -> Result<Option<Vec<u8>>, Fault> {
        Ok(self.files.get(name).map(|b| b[..want.min(b.len())].to_vec()))
    }
}

impl Disk for Shelf {
    fn whole(&mut self, name: &[u8]) -> Result<Option<Vec<u8>>, Fault> {
        Ok(self.files.get(name).cloned())
    }
}

/// Nonces that never come twice in a test, across keepers.
fn nonces(from: &Cell<u64>) -> impl FnMut() -> [u8; NONCE] + '_ {
    move || {
        from.set(from.get() + 1);
        let mut n = [0u8; NONCE];
        n[..8].copy_from_slice(&from.get().to_le_bytes());
        n
    }
}

/// What a program does to its home: a write made durable by its fsync,
/// a remove made durable by the next fsync, or a snapshot of the whole.
#[derive(Clone)]
enum Op {
    Write(&'static [u8], u64, &'static [u8]),
    Remove(&'static [u8]),
    Snapshot,
}

fn ops() -> Vec<Op> {
    vec![
        Op::Write(b"/root/.simplex/chat.db", 0, b"page one"),
        Op::Write(b"/root/.simplex/chat.db-journal", 0, b"journal"),
        Op::Write(b"/root/.simplex/chat.db", 4, b"TWO!"),
        Op::Remove(b"/root/.simplex/chat.db-journal"),
        Op::Snapshot,
        Op::Write(b"/root/.simplex/agent.db", 0, b"agent"),
        Op::Write(b"/root/.simplex/chat.db", 8, b" and three"),
        Op::Snapshot,
        Op::Write(b"/root/.simplex/agent.db", 2, b"ENT"),
        Op::Remove(b"/root/.simplex/agent.db"),
        Op::Write(b"/root/.simplex/files/a", 0, b"a file"),
    ]
}

/// `op` done by the program on `view` and made durable by `k` on `shelf`.
fn run(op: &Op, view: &mut Files, k: &mut Keeper, shelf: &mut Shelf, n: &Cell<u64>) {
    match op {
        Op::Write(path, at, bytes) => {
            let f = view.entry(path.to_vec()).or_default();
            let end = *at as usize + bytes.len();
            if f.len() < end {
                f.resize(end, 0);
            }
            f[*at as usize..end].copy_from_slice(bytes);
            k.dirty.wrote(path, *at, bytes.len() as u64);
            let data = view[&path[..]].clone();
            k.sync(Some(path), &data, &mut nonces(n), shelf).unwrap();
        }
        Op::Remove(path) => {
            view.remove(&path[..]);
            k.dirty.removed(path);
            k.sync(None, &[], &mut nonces(n), shelf).unwrap();
        }
        Op::Snapshot => {
            k.snapshot(view, &mut nonces(n), shelf).unwrap();
            k.dirty = Default::default();
        }
    }
}

fn reopen(shelf: &mut Shelf, key: &[u8; 32]) -> Result<Opened, Unopened> {
    let stand = standing(shelf, &HOME)?;
    open_home(shelf, &HOME, key, stand, MOST)
}

fn keeper_of(o: &Opened) -> Keeper {
    Keeper::new(HOME, KEY_A, o.stand, o.prev, o.deltas)
}

#[test]
fn a_home_opens_as_its_program_left_it() {
    let (mut shelf, mut view, n) = (Shelf::default(), Files::new(), Cell::new(0));
    let mut k = Keeper::new(HOME, KEY_A, Stand::default(), FIRST, 0);
    for op in ops() {
        run(&op, &mut view, &mut k, &mut shelf, &n);
        let o = reopen(&mut shelf, &KEY_A).unwrap();
        assert_eq!(o.files, view);
        assert_eq!(o.stand, k.stand());
    }
    assert_eq!(reopen(&mut Shelf::default(), &KEY_A).unwrap().files, Files::new(), "a new home");
}

/// A restart between any two writes: the home opened from the disk, a new
/// keeper going on from it, and at the end the home the program wrote,
/// with no number put twice (Shelf::put).
#[test]
fn a_restart_between_any_two_writes_gives_back_the_home() {
    let all = ops();
    for cut in 0..=all.len() {
        let (mut shelf, mut view, n) = (Shelf::default(), Files::new(), Cell::new(0));
        let mut k = Keeper::new(HOME, KEY_A, Stand::default(), FIRST, 0);
        for op in &all[..cut] {
            run(op, &mut view, &mut k, &mut shelf, &n);
        }
        drop(k);
        let o = reopen(&mut shelf, &KEY_A).unwrap();
        assert_eq!(o.files, view, "restart after {cut}");
        let mut k = keeper_of(&o);
        for op in &all[cut..] {
            run(op, &mut view, &mut k, &mut shelf, &n);
        }
        assert_eq!(
            reopen(&mut shelf, &KEY_A).unwrap().files,
            view,
            "restart after {cut}, at the end"
        );
    }
}

/// A home with a snapshot and three deltas after it, numbered 1 to 4.
fn kept() -> Shelf {
    let (mut shelf, mut view, n) = (Shelf::default(), Files::new(), Cell::new(0));
    let mut k = Keeper::new(HOME, KEY_A, Stand::default(), FIRST, 0);
    run(&Op::Write(b"/root/a", 0, b"x"), &mut view, &mut k, &mut shelf, &n);
    run(&Op::Snapshot, &mut view, &mut k, &mut shelf, &n);
    for i in 0..3u64 {
        run(&Op::Write(b"/root/a", i, b"yz"), &mut view, &mut k, &mut shelf, &n);
    }
    assert_eq!(k.stand(), Stand { snapshot: Some(2), last: Some(5) });
    let o = reopen(&mut shelf, &KEY_A).unwrap();
    assert_eq!((o.stand, o.deltas), (k.stand(), 3), "its keeper goes on from there");
    assert_eq!(o.prev, hash(&shelf.files[&name(&HOME, DELTA, 5)]));
    shelf
}

#[test]
fn a_delta_taken_from_the_middle_refuses_the_home() {
    let mut shelf = kept();
    shelf.files.remove(&name(&HOME, DELTA, 4));
    assert_eq!(reopen(&mut shelf, &KEY_A), Err(Unopened::Missing(4)));
    let mut far = kept();
    let last = far.files.remove(&name(&HOME, DELTA, 5)).unwrap();
    far.files.insert(name(&HOME, DELTA, 6 + PROBE), last);
    assert!(reopen(&mut far, &KEY_A).is_ok(), "past the probe it is not looked for");
    let mut near = kept();
    let last = near.files.remove(&name(&HOME, DELTA, 5)).unwrap();
    near.files.insert(name(&HOME, DELTA, 4 + PROBE), last);
    assert_eq!(reopen(&mut near, &KEY_A), Err(Unopened::Missing(5)));
}

#[test]
fn deltas_out_of_order_refuse_the_home() {
    let mut shelf = kept();
    let (d3, d4) = (name(&HOME, DELTA, 3), name(&HOME, DELTA, 4));
    let three = shelf.files[&d3].clone();
    let four = shelf.files.insert(d4.clone(), three).unwrap();
    shelf.files.insert(d3, four);
    assert_eq!(reopen(&mut shelf, &KEY_A), Err(Unopened::Record(3)));
}

#[test]
fn a_record_cut_or_changed_refuses_the_home() {
    for seq in [3, 5] {
        let mut shelf = kept();
        shelf.files.get_mut(&name(&HOME, DELTA, seq)).unwrap().pop();
        assert_eq!(reopen(&mut shelf, &KEY_A), Err(Unopened::Record(seq)));
        let mut flip = kept();
        *flip.files.get_mut(&name(&HOME, DELTA, seq)).unwrap().last_mut().unwrap() ^= 1;
        assert_eq!(reopen(&mut flip, &KEY_A), Err(Unopened::Record(seq)));
    }
    let mut snap = kept();
    snap.files.get_mut(&name(&HOME, SNAPSHOT, 2)).unwrap().pop();
    assert_eq!(reopen(&mut snap, &KEY_A), Err(Unopened::Record(2)));
}

#[test]
fn records_of_another_home_or_key_refuse_the_home() {
    assert_eq!(reopen(&mut kept(), &[0x32; 32]), Err(Unopened::Record(2)), "another key");
    let mut other = Shelf::default();
    let home_b = [5u8; 8];
    for (at, bytes) in kept().files {
        let theirs = String::from_utf8(at).unwrap().replace("0404040404040404", "0505050505050505");
        other.files.insert(theirs.into_bytes(), bytes);
    }
    let stand = standing(&mut other, &home_b).unwrap();
    assert_eq!(open_home(&mut other, &home_b, &KEY_A, stand, MOST), Err(Unopened::Record(2)));
}

#[test]
fn a_file_past_the_room_refuses_the_home() {
    let stand = standing(&mut kept(), &HOME).unwrap();
    assert_eq!(open_home(&mut kept(), &HOME, &KEY_A, stand, 0), Err(Unopened::Record(2)));
    assert_eq!(open_home(&mut kept(), &HOME, &KEY_A, stand, 1), Err(Unopened::Record(3)));
}

/// The keyring in memory: a new key and its seal, or the key a seal holds.
#[derive(Default)]
struct Keyring {
    made: u32,
    locked: bool,
}

impl Ring for Keyring {
    fn new_key(&mut self) -> Result<([u8; 32], Vec<u8>), Unkeyed> {
        if self.locked {
            return Err(Unkeyed::Locked);
        }
        self.made += 1;
        let key = [self.made as u8; 32];
        Ok((key, [&b"sealed:"[..], &key].concat()))
    }
    fn open_key(&mut self, sealed: &[u8]) -> Result<[u8; 32], Unkeyed> {
        if self.locked {
            return Err(Unkeyed::Locked);
        }
        sealed.strip_prefix(&b"sealed:"[..]).and_then(|k| k.try_into().ok()).ok_or(Unkeyed::Wrong)
    }
}

#[test]
fn a_new_home_is_keyed_once_and_its_key_given_back_after() {
    let (mut shelf, mut ring) = (Shelf::default(), Keyring::default());
    assert_eq!(home_key(&mut shelf, &mut ring, &HOME, Stand::default()), Ok([1; 32]));
    assert_eq!(shelf.files[&name(&HOME, KEY, 0)], [&b"sealed:"[..], &[1; 32]].concat());
    assert_eq!(home_key(&mut shelf, &mut ring, &HOME, Stand::default()), Ok([1; 32]), "kept");
    assert_eq!(ring.made, 1);
    ring.locked = true;
    assert_eq!(home_key(&mut shelf, &mut ring, &HOME, Stand::default()), Err(Unkeyed::Locked));
}

#[test]
fn records_with_no_key_beside_them_are_not_opened_under_a_new_one() {
    let mut ring = Keyring::default();
    let some = Stand { snapshot: None, last: Some(1) };
    assert_eq!(home_key(&mut Shelf::default(), &mut ring, &HOME, some), Err(Unkeyed::Gone));
    assert_eq!(ring.made, 0);
}

#[test]
fn a_key_is_had_only_once_it_is_on_the_disk() {
    let mut ring = Keyring::default();
    let mut shelf = Shelf { refuse: true, ..Shelf::default() };
    assert_eq!(home_key(&mut shelf, &mut ring, &HOME, Stand::default()), Err(Unkeyed::Disk));
    let mut lost = Shelf { lose_answer: true, ..Shelf::default() };
    let got = home_key(&mut lost, &mut ring, &HOME, Stand::default());
    assert_eq!(got, Ok([2; 32]), "taken, its answer lost, and found there");
}

/// The home the person chose to keep: its whole is its first record, under
/// a key kept beside it, and its keeper goes on from there.
#[test]
fn a_home_kept_from_now_on_opens_whole_and_goes_on() {
    let (mut shelf, mut ring, n) = (Shelf::default(), Keyring::default(), Cell::new(0));
    let mut view = Files::new();
    view.insert(b"/root/.simplex/chat.db".to_vec(), b"what came before".to_vec());
    let mut k = start_keeping(&mut shelf, &mut ring, &HOME, &view, &mut nonces(&n)).unwrap();
    assert_eq!(k.stand(), Stand { snapshot: Some(1), last: Some(1) });
    let key = [1u8; 32];
    assert_eq!(reopen(&mut shelf, &key).unwrap().files, view);
    run(&Op::Write(b"/root/.simplex/chat.db", 0, b"WHAT"), &mut view, &mut k, &mut shelf, &n);
    assert_eq!(reopen(&mut shelf, &key).unwrap().files, view);
    assert_eq!(shelf.forgets, 0, "a new home has nothing to forget");
    let again = start_keeping(&mut shelf, &mut ring, &HOME, &view, &mut nonces(&n));
    assert_eq!(again.err(), Some(Unkeyed::Kept), "never made again over itself");
    assert_eq!(ring.made, 1);
}

#[test]
fn what_a_home_left_without_its_key_is_taken_away_first() {
    let (mut ring, n) = (Keyring::default(), Cell::new(0));
    let mut view = Files::new();
    view.insert(b"/root/b".to_vec(), b"now".to_vec());
    let mut stuck = Shelf { refuse_forget: true, ..kept() };
    let got = start_keeping(&mut stuck, &mut ring, &HOME, &view, &mut nonces(&n));
    assert_eq!(got.err(), Some(Unkeyed::Disk));
    assert_eq!(ring.made, 0, "no key over what is left");
    let mut left = kept();
    start_keeping(&mut left, &mut ring, &HOME, &view, &mut nonces(&n)).unwrap();
    assert_eq!(left.forgets, 1);
    assert_eq!(reopen(&mut left, &[1; 32]).unwrap().files, view);
    assert!(!left.files.contains_key(&name(&HOME, DELTA, 5)), "the old records went");
}

#[test]
fn a_home_whose_first_record_was_not_taken_is_not_left_keyed() {
    let (mut ring, n) = (Keyring::default(), Cell::new(0));
    let mut shelf = Shelf { refuse_snapshot: true, ..Shelf::default() };
    let got = start_keeping(&mut shelf, &mut ring, &HOME, &Files::new(), &mut nonces(&n));
    assert_eq!(got.err(), Some(Unkeyed::Disk));
    assert_eq!(shelf.forgets, 1);
    assert!(shelf.files.is_empty(), "no key with no home beside it");
}

/// Started while the keyring is still locked: the kept home is refused, so
/// its program does not start on another (keep/run.rs open, start_home.rs),
/// and nothing of it is written or taken away; once unlocked it opens with
/// every chat it held.
#[test]
fn a_kept_home_under_a_locked_keyring_waits_whole_for_the_unlock() {
    let (mut shelf, mut ring, n) = (Shelf::default(), Keyring::default(), Cell::new(0));
    let mut view = Files::new();
    view.insert(b"/root/.simplex/chat.db".to_vec(), b"the chat".to_vec());
    let mut k = start_keeping(&mut shelf, &mut ring, &HOME, &view, &mut nonces(&n)).unwrap();
    run(&Op::Write(b"/root/.simplex/chat.db", 0, b"THE"), &mut view, &mut k, &mut shelf, &n);
    let (stand, before) = (k.stand(), shelf.files.clone());
    ring.locked = true;
    assert_eq!(home_key(&mut shelf, &mut ring, &HOME, stand), Err(Unkeyed::Locked));
    assert_eq!(shelf.files, before, "nothing written, nothing taken away");
    assert_eq!((ring.made, shelf.forgets), (1, 0), "no new key over it");
    ring.locked = false;
    let key = home_key(&mut shelf, &mut ring, &HOME, stand).unwrap();
    assert_eq!(reopen(&mut shelf, &key).unwrap().files, view, "every chat it held");
}
