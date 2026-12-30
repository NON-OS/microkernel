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

//! The box file calls (capsule_linux/src/linux/net/serve_one/boxfile.rs)
//! over a files folder held in memory: a put is whole before its path is
//! given, a part put is never read, the room is never passed, and a name
//! that is not plain is refused before the folder is asked.

use std::collections::BTreeMap;

use nonos_serve_wire::boxed::*;

use crate::linux::net::serve_one::boxfile::{
    answer, answer_in, Fault, Files, Keeping, Puts, FILES_ROOM, PUTS_MAX,
};

#[derive(Default)]
struct Mem {
    files: BTreeMap<Vec<u8>, Vec<u8>>,
    broken: bool,
    asked: usize,
}

impl Files for Mem {
    fn size(&mut self, name: &[u8]) -> Result<Option<u64>, Fault> {
        self.asked += 1;
        if self.broken {
            return Err(Fault);
        }
        Ok(self.files.get(name).map(|f| f.len() as u64))
    }
    fn create(&mut self, name: &[u8]) -> Result<(), Fault> {
        assert!(!self.files.contains_key(name), "never made over one that is there");
        self.files.insert(name.to_vec(), Vec::new());
        Ok(())
    }
    fn append(&mut self, name: &[u8], bytes: &[u8]) -> Result<(), Fault> {
        self.files.get_mut(name).ok_or(Fault)?.extend_from_slice(bytes);
        Ok(())
    }
    fn read(&mut self, name: &[u8], offset: u64, len: usize) -> Result<Vec<u8>, Fault> {
        let f = self.files.get(name).ok_or(Fault)?;
        let at = offset as usize;
        Ok(f[at..at + len].to_vec())
    }
    fn remove(&mut self, name: &[u8]) -> Result<(), Fault> {
        self.files.remove(name).map(|_| ()).ok_or(Fault)
    }
    fn used(&mut self) -> Result<u64, Fault> {
        if self.broken {
            return Err(Fault);
        }
        Ok(self.files.values().map(|f| f.len() as u64).sum())
    }
}

fn put(
    m: &mut Mem,
    p: &mut Puts,
    offset: u64,
    total: u64,
    name: &[u8],
    chunk: &[u8],
) -> (u8, Vec<u8>) {
    let mut body = vec![0u8; 32 + name.len() + chunk.len()];
    let n = put_body(&mut body, &Put { offset, total, name, chunk }).unwrap();
    answer(m, p, FILE_PUT, &body[..n])
}

fn get(m: &mut Mem, p: &mut Puts, offset: u64, max: u32, name: &[u8]) -> (u8, Vec<u8>) {
    let mut body = vec![0u8; 16 + name.len()];
    let n = get_body(&mut body, offset, max, name).unwrap();
    answer(m, p, FILE_GET, &body[..n])
}

fn drop_(m: &mut Mem, p: &mut Puts, name: &[u8]) -> (u8, Vec<u8>) {
    let mut body = vec![0u8; 1 + name.len()];
    let n = drop_body(&mut body, name).unwrap();
    answer(m, p, FILE_DROP, &body[..n])
}

#[test]
fn a_file_put_in_two_chunks_is_named_only_when_whole() {
    let (mut m, mut p) = (Mem::default(), Puts::default());
    assert_eq!(put(&mut m, &mut p, 0, 11, b"note.txt", b"hello "), (B_OK, vec![]));
    assert_eq!(get(&mut m, &mut p, 0, 64, b"note.txt").0, E_NOENT, "a part put is not read");
    let (status, path) = put(&mut m, &mut p, 6, 11, b"note.txt", b"world");
    assert_eq!(status, B_OK);
    assert_eq!(path, b"/root/files/note.txt");
    let (status, body) = get(&mut m, &mut p, 0, 64, b"note.txt");
    assert_eq!(status, B_OK);
    assert_eq!(got_of(&body), Some((11, &b"hello world"[..])));
    let (_, tail) = get(&mut m, &mut p, 6, 3, b"note.txt");
    assert_eq!(got_of(&tail), Some((11, &b"wor"[..])));
    let (_, past) = get(&mut m, &mut p, 20, 3, b"note.txt");
    assert_eq!(got_of(&past), Some((11, &b""[..])), "nothing past the end");
}

#[test]
fn a_put_never_writes_over_a_file_and_keeps_its_order() {
    let (mut m, mut p) = (Mem::default(), Puts::default());
    assert_eq!(put(&mut m, &mut p, 0, 2, b"a", b"ab").0, B_OK);
    assert_eq!(put(&mut m, &mut p, 0, 2, b"a", b"cd").0, E_EXIST);
    assert_eq!(m.files[&b"a"[..]], b"ab");
    assert_eq!(put(&mut m, &mut p, 0, 6, b"b", b"12").0, B_OK);
    assert_eq!(put(&mut m, &mut p, 0, 6, b"b", b"12").0, E_SEQ, "begun again");
    assert_eq!(put(&mut m, &mut p, 3, 6, b"b", b"45").0, E_SEQ, "a gap");
    assert_eq!(put(&mut m, &mut p, 1, 6, b"b", b"23").0, E_SEQ, "an overlap");
    assert_eq!(put(&mut m, &mut p, 2, 7, b"b", b"34").0, E_SEQ, "another total");
    assert_eq!(put(&mut m, &mut p, 2, 6, b"c", b"34").0, E_SEQ, "never begun");
    assert_eq!(put(&mut m, &mut p, 2, 6, b"b", b"34").0, B_OK);
    assert_eq!(put(&mut m, &mut p, 4, 6, b"b", b"56").1, b"/root/files/b");
    assert_eq!(m.files[&b"b"[..]], b"123456");
}

#[test]
fn the_room_is_never_passed_and_is_said() {
    let (mut m, mut p) = (Mem::default(), Puts::default());
    assert_eq!(put(&mut m, &mut p, 0, FILES_ROOM + 1, b"big", b"").0, E_FULL);
    assert!(m.files.is_empty(), "nothing written");
    assert_eq!(put(&mut m, &mut p, 0, FILES_ROOM - 4, b"held", b"x").0, B_OK);
    assert_eq!(put(&mut m, &mut p, 0, 4, b"fits", b"").0, E_FULL, "a part put holds its room");
    let (status, body) = answer(&mut m, &mut p, FILE_ROOM, &[]);
    assert_eq!(status, B_OK);
    assert_eq!(room_of(&body), Some((1, FILES_ROOM)));
    assert_eq!(answer(&mut m, &mut p, FILE_ROOM, &[0]).0, E_LEN);
    assert_eq!(drop_(&mut m, &mut p, b"held").0, B_OK);
    assert_eq!(put(&mut m, &mut p, 0, 4, b"fits", b"").0, B_OK, "dropping frees it");
}

#[test]
fn only_a_few_puts_are_open_at_once() {
    let (mut m, mut p) = (Mem::default(), Puts::default());
    for i in 0..PUTS_MAX {
        let name = format!("part{i}");
        assert_eq!(put(&mut m, &mut p, 0, 9, name.as_bytes(), b"x").0, B_OK);
    }
    assert_eq!(put(&mut m, &mut p, 0, 9, b"one-more", b"x").0, E_BUSY);
    assert_eq!(put(&mut m, &mut p, 0, 1, b"whole", b"x").0, E_BUSY);
    assert_eq!(drop_(&mut m, &mut p, b"part0").0, B_OK);
    assert_eq!(put(&mut m, &mut p, 0, 9, b"one-more", b"x").0, B_OK);
}

#[test]
fn a_name_that_is_not_plain_is_refused_before_the_folder_is_asked() {
    let (mut m, mut p) = (Mem::default(), Puts::default());
    for bad in [&b".."[..], b".x", b"a/b", b"a\nb", &[b'n'; NAME_MAX + 1][..]] {
        m.asked = 0;
        assert_eq!(put(&mut m, &mut p, 0, 1, bad, b"x").0, E_NAME, "{bad:?}");
        assert_eq!(get(&mut m, &mut p, 0, 1, bad).0, E_NAME);
        assert_eq!(drop_(&mut m, &mut p, bad).0, E_NAME);
        assert_eq!(m.asked, 0);
    }
    assert!(m.files.is_empty());
}

#[test]
fn a_missing_file_a_broken_folder_and_a_bad_body_say_so() {
    let (mut m, mut p) = (Mem::default(), Puts::default());
    assert_eq!(get(&mut m, &mut p, 0, 1, b"none").0, E_NOENT);
    assert_eq!(drop_(&mut m, &mut p, b"none").0, E_NOENT);
    assert_eq!(answer(&mut m, &mut p, FILE_GET, b"short").0, E_LEN);
    assert_eq!(answer(&mut m, &mut p, FILE_PUT, b"").0, E_LEN);
    assert_eq!(answer(&mut m, &mut p, 9, b"").0, E_LEN);
    m.broken = true;
    assert_eq!(put(&mut m, &mut p, 0, 1, b"a", b"x").0, E_IO);
    assert_eq!(get(&mut m, &mut p, 0, 1, b"a").0, E_IO);
    assert_eq!(answer(&mut m, &mut p, FILE_ROOM, &[]).0, E_IO);
}

/// The run's kept home as the KEEP call sees it: what it was asked, and
/// whether keeping can be had at all (a live session keeps nothing).
#[derive(Default)]
struct Home {
    can_keep: bool,
    kept: bool,
    save_fails: bool,
    asked: Vec<u8>,
}

impl Keeping for Home {
    fn state(&mut self) -> [u8; 2] {
        match self.kept {
            true => [KEPT_KEPT, SAVED_DONE],
            false => [KEPT_LIVE, SAVED_NOT_YET],
        }
    }
    fn keep(&mut self) -> Result<(), Fault> {
        self.asked.push(KEEP_ON);
        self.kept = self.can_keep;
        if self.can_keep {
            Ok(())
        } else {
            Err(Fault)
        }
    }
    fn forget(&mut self) -> Result<(), Fault> {
        self.asked.push(KEEP_FORGET);
        self.kept = false;
        Ok(())
    }
    fn save(&mut self) -> Result<(), Fault> {
        self.asked.push(KEEP_SAVE);
        if self.save_fails {
            Err(Fault)
        } else {
            Ok(())
        }
    }
}

/// The window closing asks the box to put a kept home on the disk whole
/// before its core is ended with it, and is told when that failed.
#[test]
fn the_window_closing_saves_the_home_and_hears_a_failed_save() {
    let (mut m, mut p) = (Mem::default(), Puts::default());
    let mut h = Home { can_keep: true, kept: true, ..Home::default() };
    let saved = answer_in(Some(&mut m), &mut h, &mut p, KEEP, &[KEEP_SAVE]);
    assert_eq!(saved, (B_OK, vec![KEPT_KEPT, SAVED_DONE]));
    assert_eq!(h.asked, vec![KEEP_SAVE], "asked of the home, once");
    h.save_fails = true;
    assert_eq!(answer_in(Some(&mut m), &mut h, &mut p, KEEP, &[KEEP_SAVE]).0, E_IO);
}

#[test]
fn a_live_session_keeps_nothing() {
    let (mut m, mut p, mut h) = (Mem::default(), Puts::default(), Home::default());
    let live = (B_OK, vec![KEPT_LIVE, SAVED_NOT_YET]);
    assert_eq!(answer_in(Some(&mut m), &mut h, &mut p, KEEP, &[KEEP_STATE]), live);
    assert_eq!(answer_in(Some(&mut m), &mut h, &mut p, KEEP, &[KEEP_FORGET]), live);
    let on = answer_in(Some(&mut m), &mut h, &mut p, KEEP, &[KEEP_ON]);
    assert_eq!(on.0, E_IO, "not kept, and not said to be");
    assert_eq!(answer_in(Some(&mut m), &mut h, &mut p, KEEP, &[4]).0, E_LEN);
    assert_eq!(answer(&mut m, &mut p, KEEP, &[KEEP_STATE]).0, E_LEN, "not a file call");
}

/// Keeping is asked of the run's home, and the answer is where it stands
/// once that is done; a run with no home keeps none.
#[test]
fn the_keep_call_keeps_and_forgets_the_home() {
    let (mut m, mut p) = (Mem::default(), Puts::default());
    let mut h = Home { can_keep: true, ..Home::default() };
    let kept = (B_OK, vec![KEPT_KEPT, SAVED_DONE]);
    assert_eq!(answer_in(Some(&mut m), &mut h, &mut p, KEEP, &[KEEP_ON]), kept);
    assert_eq!(answer_in(Some(&mut m), &mut h, &mut p, KEEP, &[KEEP_STATE]), kept);
    let live = (B_OK, vec![KEPT_LIVE, SAVED_NOT_YET]);
    assert_eq!(answer_in(Some(&mut m), &mut h, &mut p, KEEP, &[KEEP_FORGET]), live);
    assert_eq!(h.asked, vec![KEEP_ON, KEEP_FORGET]);
    let mut none = Home { can_keep: true, ..Home::default() };
    assert_eq!(answer_in(None, &mut none, &mut p, KEEP, &[KEEP_ON]).0, E_NOHOME);
    assert_eq!(answer_in(None, &mut none, &mut p, KEEP, &[KEEP_FORGET]), live);
    assert_eq!(none.asked, vec![KEEP_FORGET], "no home is kept, and forgetting is said");
    assert_eq!(answer_in(Some(&mut m), &mut none, &mut p, KEEP, &[]).0, E_LEN);
    assert_eq!(none.asked.len(), 1);
}

/// A run with no home has no private /root: its file calls are refused
/// before any folder is asked, and it still says it keeps nothing.
#[test]
fn a_run_with_no_home_takes_no_file() {
    let mut p = Puts::default();
    let mut body = vec![0u8; 64];
    let n = put_body(&mut body, &Put { offset: 0, total: 1, name: b"a", chunk: b"x" }).unwrap();
    assert_eq!(answer_in(None, &mut Home::default(), &mut p, FILE_PUT, &body[..n]).0, E_NOHOME);
    let n = get_body(&mut body, 0, 1, b"a").unwrap();
    assert_eq!(answer_in(None, &mut Home::default(), &mut p, FILE_GET, &body[..n]).0, E_NOHOME);
    assert_eq!(answer_in(None, &mut Home::default(), &mut p, FILE_ROOM, &[]).0, E_NOHOME);
    let n = drop_body(&mut body, b"a").unwrap();
    assert_eq!(answer_in(None, &mut Home::default(), &mut p, FILE_DROP, &body[..n]).0, E_NOHOME);
    assert_eq!(
        answer_in(None, &mut Home::default(), &mut p, KEEP, &[KEEP_STATE]),
        (B_OK, vec![KEPT_LIVE, SAVED_NOT_YET])
    );
    let mut m = Mem::default();
    let n = put_body(&mut body, &Put { offset: 0, total: 1, name: b"a", chunk: b"x" }).unwrap();
    assert_eq!(
        answer_in(Some(&mut m), &mut Home::default(), &mut p, FILE_PUT, &body[..n]).0,
        B_OK,
        "with a home"
    );
}

/// The folder a placed file lands in is the run's private one only when the
/// run has a home; the personality keeps no listing of a private folder.
#[test]
fn a_placed_file_is_in_a_private_folder_when_the_run_has_a_home() {
    use crate::private_rule::private_for;
    assert!(private_for(b"/root/files/photo.jpg", true));
    assert!(!private_for(b"/root/files/photo.jpg", false));
}
