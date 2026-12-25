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

//! A large file copied a slice at a time: the footer says how far it has
//! got in plain words, Cancel and a disk that fills mid-copy leave no part
//! of it, and a copy the disk has no room for is refused before anything
//! is made.

use std::cell::RefCell;
use std::rc::Rc;

use files_screen_proofs::fm::clipboard::Clip;
use files_screen_proofs::fm::clipboard_paste::{cancel_copy, streamed, tick_copy};
use files_screen_proofs::fm::copy_job::{
    begin, fits, size_words, CopyJob, Sink, Source, Step, CANCELLED, CHUNK, COPIED, LARGE, NO_ROOM,
    PER_TICK,
};
use files_screen_proofs::fm::full_words::{CAN_ONLY_READ, FULL, LOST, UNREAD, WRITE_STOPPED};
use files_screen_proofs::fm::undo::{Op, UndoStack};
use nonos_app_skeleton::clients::vfs::{NO_SPACE, READ_ONLY};

const GB: u64 = 1024 * 1024 * 1024;
const MB: u64 = 1024 * 1024;

/// A file of `len` bytes, each its offset's low byte, that may stop
/// answering at `fail_at`.
struct FakeSource {
    len: u64,
    at: u64,
    fail_at: Option<u64>,
}

impl FakeSource {
    fn new(len: u64) -> Self {
        FakeSource { len, at: 0, fail_at: None }
    }
}

impl Source for FakeSource {
    fn read(&mut self, want: usize, out: &mut Vec<u8>) -> Result<usize, &'static str> {
        if self.fail_at.is_some_and(|at| self.at >= at) {
            return Err("vfs read failed");
        }
        let n = want.min((self.len - self.at) as usize);
        out.extend((self.at..self.at + n as u64).map(|i| i as u8));
        self.at += n as u64;
        Ok(n)
    }
}

/// The disk the copy lands on: what is written, whether it is still there,
/// and the room it has.
#[derive(Default)]
struct Landed {
    bytes: Vec<u8>,
    made: bool,
    removed: bool,
}

struct FakeSink {
    disk: Rc<RefCell<Landed>>,
    room: u64,
    /// Every write refused with this, as by a disk that stopped taking them.
    refuse: Option<&'static str>,
}

impl Sink for FakeSink {
    fn append(&mut self, data: &[u8]) -> Result<(), &'static str> {
        if let Some(e) = self.refuse {
            return Err(e);
        }
        let mut disk = self.disk.borrow_mut();
        if disk.bytes.len() as u64 + data.len() as u64 > self.room {
            return Err(NO_SPACE);
        }
        disk.bytes.extend_from_slice(data);
        Ok(())
    }

    fn remove(self) {
        let mut disk = self.disk.borrow_mut();
        disk.bytes.clear();
        disk.made = false;
        disk.removed = true;
    }
}

fn sink(room: u64) -> (FakeSink, Rc<RefCell<Landed>>) {
    let disk = Rc::new(RefCell::new(Landed { made: true, ..Landed::default() }));
    (FakeSink { disk: disk.clone(), room, refuse: None }, disk)
}

fn job(len: u64, room: u64) -> (CopyJob<FakeSource, FakeSink>, Rc<RefCell<Landed>>) {
    let (k, disk) = sink(room);
    (CopyJob::new(FakeSource::new(len), k, len, "/docs/film.mkv".into()), disk)
}

#[test]
fn progress_is_said_in_plain_words() {
    let (mut j, _) = job(4 * GB, u64::MAX);
    assert_eq!(j.words(), "Copying 0 bytes of 4.0 GB");
    j.done = GB + GB / 4;
    assert_eq!(j.words(), "Copying 1.2 GB of 4.0 GB");
    assert_eq!(size_words(512), "512 bytes");
    assert_eq!(size_words(3 * MB + MB / 2), "3.5 MB");
    assert_eq!(size_words(20 * 1024), "20.0 KB");
}

#[test]
fn each_step_moves_about_its_budget_and_the_copy_ends_whole() {
    let len = 5 * MB + 123;
    let (mut j, disk) = job(len, u64::MAX);
    assert_eq!(j.step(PER_TICK), Step::Going);
    assert_eq!(j.done, PER_TICK, "a step stops once its budget is moved");
    assert_eq!(j.step(PER_TICK), Step::Going);
    assert_eq!(j.step(PER_TICK), Step::Done);
    assert_eq!(j.done, len);
    let disk = disk.borrow();
    assert!(disk.made && !disk.removed);
    assert_eq!(disk.bytes.len() as u64, len);
    assert!(disk.bytes.iter().enumerate().all(|(i, &b)| b == i as u8), "every byte in order");
}

#[test]
fn a_step_reads_no_more_than_a_chunk_at_a_time() {
    let (mut j, _) = job(3 * CHUNK as u64, u64::MAX);
    assert_eq!(j.step(1), Step::Going);
    assert_eq!(j.done, CHUNK as u64);
}

#[test]
fn cancel_leaves_no_part_of_the_copy() {
    let (mut j, disk) = job(64 * MB, u64::MAX);
    j.step(PER_TICK);
    assert!(!disk.borrow().bytes.is_empty());
    let mut running = Some(j);
    let mut status: &'static [u8] = b"";
    assert!(cancel_copy(&mut running, &mut status));
    assert!(running.is_none());
    assert_eq!(status, CANCELLED);
    let disk = disk.borrow();
    assert!(disk.removed && !disk.made && disk.bytes.is_empty(), "the partial file is gone");
}

#[test]
fn cancel_with_no_copy_running_does_nothing() {
    let mut running: Option<CopyJob<FakeSource, FakeSink>> = None;
    let mut status: &'static [u8] = b"pasted";
    assert!(!cancel_copy(&mut running, &mut status));
    assert_eq!(status, b"pasted");
}

#[test]
fn a_disk_that_fills_mid_copy_says_full_and_keeps_no_part() {
    let (j, disk) = job(16 * MB, 3 * MB);
    let mut running = Some(j);
    let (mut status, mut undo): (&'static [u8], _) = (b"", UndoStack::default());
    assert!(tick_copy(&mut running, PER_TICK, &mut status, &mut undo));
    assert!(running.is_some(), "the first 2 MB fit");
    assert!(tick_copy(&mut running, PER_TICK, &mut status, &mut undo));
    assert!(running.is_none());
    assert_eq!(status, FULL);
    assert!(undo.is_empty(), "nothing to undo where nothing was kept");
    assert!(disk.borrow().removed && disk.borrow().bytes.is_empty());
}

#[test]
fn a_source_that_stops_answering_keeps_no_part() {
    let (k, disk) = sink(u64::MAX);
    let src = FakeSource { len: 16 * MB, at: 0, fail_at: Some(3 * MB) };
    let mut j = CopyJob::new(src, k, 16 * MB, "/docs/film.mkv".into());
    assert_eq!(j.step(PER_TICK), Step::Going);
    assert_eq!(j.step(PER_TICK), Step::Lost("vfs read failed"));
    assert!(disk.borrow().removed && disk.borrow().bytes.is_empty());
}

#[test]
fn a_finished_copy_is_kept_and_undo_takes_it_away() {
    let (j, disk) = job(LARGE, u64::MAX);
    let mut running = Some(j);
    let (mut status, mut undo): (&'static [u8], _) = (b"", UndoStack::default());
    while running.is_some() {
        assert!(tick_copy(&mut running, PER_TICK, &mut status, &mut undo));
    }
    assert_eq!(status, COPIED);
    assert!(disk.borrow().made && !disk.borrow().removed);
    assert!(matches!(undo.pop(), Some(Op::Unlink { path }) if path == "/docs/film.mkv"));
    assert!(!tick_copy(&mut running, PER_TICK, &mut status, &mut undo), "no copy, no tick");
}

#[test]
fn no_room_is_said_before_anything_is_opened_or_made() {
    let opened = RefCell::new(false);
    let made = RefCell::new(false);
    let started: Result<CopyJob<FakeSource, FakeSink>, _> = begin(
        4 * GB,
        Some(GB),
        "/docs/film.mkv".into(),
        || {
            *opened.borrow_mut() = true;
            Ok(FakeSource::new(4 * GB))
        },
        || {
            *made.borrow_mut() = true;
            Ok(sink(u64::MAX).0)
        },
    );
    assert_eq!(started.err(), Some(NO_ROOM));
    assert!(NO_ROOM.starts_with(b"Not enough room"));
    assert!(!*opened.borrow() && !*made.borrow());
}

#[test]
fn the_room_check_lets_an_exact_fit_and_an_unsaid_budget_through() {
    assert!(fits(GB, Some(GB)));
    assert!(!fits(GB + 1, Some(GB)));
    assert!(fits(4 * GB, None), "a vfs that sends no budget is let try");
    let started = begin(
        LARGE,
        Some(LARGE),
        "/d/f".into(),
        || Ok(FakeSource::new(LARGE)),
        || Ok(sink(u64::MAX).0),
    );
    assert!(started.is_ok_and(|j| j.total == LARGE && j.done == 0));
}

#[test]
fn a_name_already_taken_is_refused_and_left_as_it_was() {
    let started: Result<CopyJob<FakeSource, FakeSink>, _> =
        begin(LARGE, None, "/d/f".into(), || Ok(FakeSource::new(LARGE)), || Err("already exists"));
    assert_eq!(started.err(), Some(&b"already exists"[..]));
}

fn clip(path: &str, is_dir: bool, cut: bool) -> Clip {
    Clip { path: path.into(), is_dir, cut }
}

#[test]
fn only_one_large_file_copied_goes_a_slice_at_a_time() {
    let big = |_: &str| Some((LARGE, false));
    let small = |_: &str| Some((LARGE - 1, false));
    assert_eq!(streamed(&[clip("/a/film.mkv", false, false)], big), Some(LARGE));
    assert_eq!(streamed(&[clip("/a/notes.txt", false, false)], small), None);
    assert_eq!(streamed(&[clip("/a/film.mkv", false, true)], big), None, "a move is a rename");
    assert_eq!(streamed(&[clip("/a/films", true, false)], |_| Some((LARGE, true))), None);
    let two = [clip("/a/film.mkv", false, false), clip("/a/b.mkv", false, false)];
    assert_eq!(streamed(&two, big), None);
    assert_eq!(streamed(&[clip("/a/gone", false, false)], |_| None), None);
}

/// Run `job` on the ticks to its end: the status it ends with.
fn run(job: CopyJob<FakeSource, FakeSink>) -> (&'static [u8], UndoStack) {
    let mut running = Some(job);
    let (mut status, mut undo): (&'static [u8], _) = (b"", UndoStack::default());
    while running.is_some() {
        assert!(tick_copy(&mut running, PER_TICK, &mut status, &mut undo));
    }
    (status, undo)
}

#[test]
fn a_stick_pulled_out_mid_copy_is_said_plainly_and_keeps_no_part() {
    // The file's drive stops answering 5 MiB in, as a stick pulled out does.
    let (k, disk) = sink(u64::MAX);
    let src = FakeSource { len: 64 * MB, at: 0, fail_at: Some(5 * MB) };
    let (status, undo) = run(CopyJob::new(src, k, 64 * MB, "/docs/film.mkv".into()));
    assert_eq!(status, LOST);
    assert!(undo.is_empty(), "nothing to undo where nothing was kept");
    assert!(disk.borrow().removed && disk.borrow().bytes.is_empty());
    assert!(!status.starts_with(b"vfs"), "the words are the client's, not a person's");
}

#[test]
fn a_write_refused_for_no_named_reason_is_said_plainly_and_keeps_no_part() {
    let disk = Rc::new(RefCell::new(Landed { made: true, ..Landed::default() }));
    let k = FakeSink { disk: disk.clone(), room: u64::MAX, refuse: Some("vfs write failed") };
    let (status, _) = run(CopyJob::new(FakeSource::new(LARGE), k, LARGE, "/docs/f".into()));
    assert_eq!(status, WRITE_STOPPED);
    assert!(disk.borrow().removed && disk.borrow().bytes.is_empty());
    // A disk turned read only under the copy is said as one.
    let disk = Rc::new(RefCell::new(Landed { made: true, ..Landed::default() }));
    let k = FakeSink { disk: disk.clone(), room: u64::MAX, refuse: Some(READ_ONLY) };
    let (status, _) = run(CopyJob::new(FakeSource::new(LARGE), k, LARGE, "/docs/f".into()));
    assert_eq!(status, CAN_ONLY_READ);
    assert!(disk.borrow().removed);
}

#[test]
fn a_copy_to_a_read_only_disk_or_of_a_file_that_will_not_open_makes_nothing() {
    let made = RefCell::new(false);
    let to_ro: Result<CopyJob<FakeSource, FakeSink>, _> =
        begin(LARGE, None, "/pkg/f".into(), || Ok(FakeSource::new(LARGE)), || Err(READ_ONLY));
    assert_eq!(to_ro.err(), Some(CAN_ONLY_READ));
    let gone: Result<CopyJob<FakeSource, FakeSink>, _> = begin(
        LARGE,
        None,
        "/docs/f".into(),
        || Err("vfs open failed"),
        || {
            *made.borrow_mut() = true;
            Ok(sink(u64::MAX).0)
        },
    );
    assert_eq!(gone.err(), Some(UNREAD));
    assert!(!*made.borrow(), "nothing was made for a file that would not open");
}
