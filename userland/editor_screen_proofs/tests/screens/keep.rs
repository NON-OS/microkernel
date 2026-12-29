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

//! Save and Keep from the Editor: the file the Editor saved goes to Files,
//! the person says yes or no there, and only a yes keeps it through a
//! power off. Files here is the real pick desk over a disk that keeps
//! what it is asked to keep, as Files' store does.

use std::collections::BTreeMap;

use editor_screen_proofs::editor::keep_ask::{
    ASKED, FILES_GONE, FULL, KEPT, LONG_PATH, NO_FILES, SAID_NO, SHUT,
};
use editor_screen_proofs::editor::save_keep::{ask_keep, keep_tick};
use editor_screen_proofs::editor::state::State;
use nonos_pick_wire::{pick_decode, Desk, Sender, Store, StoreFailed, E_FULL, E_IO, E_SHUT};

const NOTES: &str = "/home/nonos/notes.txt";
const EDITOR: Sender<'static> = Sender { group: 52, in_front: true, name: "app.text_editor" };
const FILES_PID: u32 = 31;

/// The disk: the files of this start, and what a power off keeps.
#[derive(Default)]
struct Disk {
    files: BTreeMap<String, Vec<u8>>,
    kept: BTreeMap<String, Vec<u8>>,
    refuse: Option<u8>,
}

impl Disk {
    fn power_off_and_start(&mut self) {
        self.files = self.kept.clone();
    }
}

impl Store for Disk {
    fn read(&mut self, _: &str, _: u64, _: usize) -> Result<Vec<u8>, StoreFailed> {
        Err(StoreFailed)
    }
    fn exists(&mut self, path: &str) -> bool {
        self.files.contains_key(path)
    }
    fn create(&mut self, _: &str) -> Result<(), StoreFailed> {
        Err(StoreFailed)
    }
    fn append(&mut self, _: &str, _: &[u8]) -> Result<(), StoreFailed> {
        Err(StoreFailed)
    }
    fn remove(&mut self, _: &str) {}
    fn finish(&mut self, _: &str, _: &str) -> Result<(), StoreFailed> {
        Err(StoreFailed)
    }
    fn keep(&mut self, path: &str) -> Result<(), u8> {
        if let Some(status) = self.refuse {
            return Err(status);
        }
        let bytes = self.files.get(path).ok_or(E_IO)?.clone();
        self.kept.insert(path.into(), bytes);
        Ok(())
    }
}

/// Files over `disk`: each frame the Editor sends, answered by the desk.
struct Files {
    desk: Desk,
    disk: Disk,
    calls: usize,
}

impl Files {
    fn with(path: &str, bytes: &[u8]) -> Files {
        let mut disk = Disk::default();
        disk.files.insert(path.into(), bytes.to_vec());
        Files { desk: Desk::new(), disk, calls: 0 }
    }

    fn answer(&mut self, frame: &[u8]) -> Option<(u8, Vec<u8>, u32)> {
        self.calls += 1;
        let reply = self.desk.call(&EDITOR, frame, 0, &mut self.disk);
        let f = pick_decode(&reply)?;
        Some((f.status, f.body.to_vec(), FILES_PID))
    }
}

fn saved_at(path: &str) -> State {
    let mut st = State::new();
    st.path[..path.len()].copy_from_slice(path.as_bytes());
    st.path_len = path.len();
    st
}

fn asks(st: &mut State, files: &mut Files) {
    let path = st.path[..st.path_len].to_vec();
    ask_keep(st, &path, 1_000, &mut |f| files.answer(f));
}

fn ticks(st: &mut State, files: &mut Files, now: u64) -> bool {
    keep_tick(st, now, &mut |f| files.answer(f))
}

#[test]
fn a_file_saved_in_the_editor_and_kept_at_the_persons_word_is_there_after_power_off() {
    let mut files = Files::with(NOTES, b"remember the backup");
    let mut st = saved_at(NOTES);
    asks(&mut st, &mut files);
    assert_eq!(st.status, ASKED);
    assert!(!ticks(&mut st, &mut files, 1_200), "asked again only after POLL_MS");
    assert_eq!(files.calls, 1);
    assert!(!ticks(&mut st, &mut files, 1_600), "the person has not answered");
    assert!(files.disk.kept.is_empty(), "nothing kept before the yes");
    assert_eq!(files.desk.choose_keep(&mut files.disk), nonos_pick_wire::P_OK);
    assert!(ticks(&mut st, &mut files, 2_200));
    assert_eq!((st.status, st.keep_wait), (KEPT, None));
    files.disk.power_off_and_start();
    assert_eq!(files.disk.files.get(NOTES).map(Vec::as_slice), Some(&b"remember the backup"[..]));
}

#[test]
fn a_no_in_files_keeps_nothing_and_the_editor_says_so() {
    let mut files = Files::with(NOTES, b"not this");
    let mut st = saved_at(NOTES);
    asks(&mut st, &mut files);
    files.desk.refuse();
    assert!(ticks(&mut st, &mut files, 2_000));
    assert_eq!(st.status, SAID_NO);
    files.disk.power_off_and_start();
    assert!(files.disk.files.is_empty());
}

#[test]
fn a_full_disk_keeps_the_copy_before_and_a_start_that_keeps_nothing_says_why() {
    for (refused, words) in [(E_FULL, FULL), (E_SHUT, SHUT)] {
        let mut files = Files::with(NOTES, b"saved again");
        files.disk.kept.insert(NOTES.into(), b"kept before".to_vec());
        files.disk.refuse = Some(refused);
        let mut st = saved_at(NOTES);
        asks(&mut st, &mut files);
        files.desk.choose_keep(&mut files.disk);
        assert!(ticks(&mut st, &mut files, 2_000));
        assert_eq!(st.status, words);
        files.disk.power_off_and_start();
        assert_eq!(files.disk.files.get(NOTES).map(Vec::as_slice), Some(&b"kept before"[..]));
    }
}

#[test]
fn without_files_or_with_a_path_it_cannot_keep_the_editor_says_so_and_waits_for_nothing() {
    let mut st = saved_at(NOTES);
    ask_keep(&mut st, NOTES.as_bytes(), 0, &mut |_| None);
    assert_eq!((st.status, st.keep_wait), (NO_FILES, None));
    let mut files = Files::with("/home/nonos/n\u{e9}e.txt", b"x");
    let mut st = saved_at("/home/nonos/n\u{e9}e.txt");
    asks(&mut st, &mut files);
    assert_eq!((st.status, files.calls), (LONG_PATH, 0), "Files is not asked at all");
    let mut files = Files::with(NOTES, b"x");
    let mut st = saved_at(NOTES);
    asks(&mut st, &mut files);
    assert!(!ticks(&mut st, &mut files, 2_000), "the person has not answered");
    assert!(keep_tick(&mut st, 3_000, &mut |_| None));
    assert_eq!(st.status, FILES_GONE, "a Files that went away");
}
