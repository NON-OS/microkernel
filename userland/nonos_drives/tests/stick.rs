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

//! A stick from the person's side: plugged in, it is shown by its label and
//! size at the first look; one of a format not read here says so and is
//! never written; one the kernel grants no writes opens read-only and says
//! so; Eject puts every write on the medium before it says "Safe to
//! remove", and a flush that fails says to keep it in.

#[path = "common/fake.rs"]
mod fake;
#[path = "common/images.rs"]
mod images;

use fake::FakeStick;
use images::image;
use nonos_drives::access::{Access, Closed, ReadOnly};
use nonos_drives::stick::Source;
use nonos_drives::words::{detail, note, title, NOT_OPENABLE, NO_WRITES, UNKNOWN};
use nonos_drives::{EjectState, Shown, Watch, POLL_MS};
use nonos_foreign_fs::fat::Fat;
use nonos_foreign_fs::look::Format;

fn stick(name: &str) -> FakeStick {
    FakeStick::new(image(name))
}

fn drive(w: &Watch) -> &nonos_drives::watch::Drive {
    match w.shown() {
        Shown::Drive(d) => d,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_stick_plugged_in_is_shown_by_label_and_size_at_the_next_look() {
    let mut s = stick("fat32");
    s.present = false;
    let mut w = Watch::new(true);
    assert!(!w.tick(0, &mut s));
    assert_eq!(*w.shown(), Shown::Empty);
    s.present = true;
    // Plugged in just after a look: not looked for again until POLL_MS.
    assert!(!w.tick(1, &mut s));
    assert!(w.tick(POLL_MS, &mut s));
    let d = drive(&w);
    assert_eq!(title(d), "NONOS32");
    assert_eq!(d.format, Some(Format::Fat32));
    assert_eq!(d.access, Access::ReadWrite);
    assert!(detail(d).ends_with(" · FAT32"), "{}", detail(d));
    assert_eq!(note(w.shown()), None);
    // At most two looks apart from the plug: well inside 2 s.
    const { assert!(2 * POLL_MS <= 2000) };
}

#[test]
fn the_same_stick_is_looked_at_once_and_a_swapped_one_afresh() {
    let mut s = stick("fat16");
    let mut w = Watch::new(true);
    assert!(w.tick(0, &mut s));
    let reads = s.reads;
    for t in 1..20 {
        assert!(!w.tick(t * POLL_MS, &mut s));
    }
    assert_eq!(s.reads, reads, "a stick in use is not looked at again");
    s.swap(image("exfat"));
    assert!(w.tick(20 * POLL_MS, &mut s));
    assert_eq!(title(drive(&w)), "NONOSX");
    s.present = false;
    assert!(w.tick(21 * POLL_MS, &mut s));
    assert_eq!(*w.shown(), Shown::Empty);
    assert_eq!(note(w.shown()), None);
}

#[test]
fn a_stick_of_no_format_read_here_says_so_and_is_never_written() {
    let mut s = FakeStick::new(vec![0u8; 8192 * 512]);
    let mut w = Watch::new(true);
    w.tick(0, &mut s);
    let d = drive(&w);
    assert_eq!(d.access, Access::Closed(Closed::Unknown));
    assert_eq!(title(d), "USB drive");
    assert_eq!(detail(d), "4.2 MB");
    assert_eq!(note(w.shown()).as_deref(), Some(UNKNOWN));
    assert_eq!(w.writable(), None);
    assert!(w.eject(&mut s));
    assert_eq!(drive(&w).eject, EjectState::Safe);
    assert_eq!((s.writes, s.flushes), (0, 0));
}

#[test]
fn a_damaged_volume_says_why_and_is_never_written() {
    let mut img = image("fat32");
    img[16] = 0;
    let mut s = FakeStick::new(img);
    let mut w = Watch::new(true);
    w.tick(0, &mut s);
    assert!(matches!(drive(&w).access, Access::Closed(Closed::Unreadable(_))));
    let line = note(w.shown()).unwrap();
    assert!(line.starts_with("This drive can't be read (the volume is damaged"), "{line}");
    assert!(line.ends_with("so nothing on it is changed"), "{line}");
    assert_eq!(w.writable(), None);
}

#[test]
fn without_the_write_right_a_stick_opens_read_only_and_says_so() {
    let mut s = stick("exfat");
    s.may_write = false;
    let mut w = Watch::new(false);
    w.tick(0, &mut s);
    assert_eq!(drive(&w).access, Access::ReadOnly(ReadOnly::NoWriteRight));
    assert_eq!(note(w.shown()).as_deref(), Some(NO_WRITES));
    assert_eq!(w.writable(), None);
    assert!(w.eject(&mut s));
    assert_eq!(note(w.shown()).as_deref(), Some("Safe to remove NONOSX"));
    assert_eq!(s.flushes, 0, "nothing was written, so nothing is flushed");
}

#[test]
fn ntfs_opens_read_only_by_its_format() {
    let mut s = stick("ntfs");
    let mut w = Watch::new(true);
    w.tick(0, &mut s);
    assert_eq!(drive(&w).access, Access::ReadOnly(ReadOnly::Format(Format::Ntfs)));
    assert_eq!(note(w.shown()).as_deref(), Some("NTFS drives open read-only"));
    assert_eq!(w.writable(), None);
}

#[test]
fn without_the_read_right_the_card_says_drives_cannot_be_opened() {
    let mut s = stick("fat32");
    s.may_read = false;
    let mut w = Watch::new(false);
    assert!(w.tick(0, &mut s));
    assert_eq!(*w.shown(), Shown::NotOpenable);
    assert_eq!(note(w.shown()).as_deref(), Some(NOT_OPENABLE));
    assert_eq!(s.reads, 0);
}

fn write_one(w: &mut Watch, s: &mut FakeStick, path: &str, data: &[u8]) {
    let generation = w.writable().expect("writable");
    let sectors = drive(w).stat.sectors;
    let mut fat =
        Fat::mount(Source { stick: &mut *s, sectors, generation: Some(generation) }).unwrap();
    fat.write_file(path, data).unwrap();
    w.wrote();
}

#[test]
fn eject_puts_every_write_on_the_medium_before_it_says_safe() {
    let mut s = stick("fat32");
    let mut w = Watch::new(true);
    w.tick(0, &mut s);
    write_one(&mut w, &mut s, "/notes.txt", b"plugged in, written, ejected");
    // Each file write flushes at its end; a sector written since, still in
    // the stick's cache, is what Eject must put down.
    let generation = w.writable().unwrap();
    let sectors = drive(&w).stat.sectors;
    let last = sectors - 1;
    let mut src = Source { stick: &mut s, sectors, generation: Some(generation) };
    nonos_foreign_fs::SectorsMut::write(&mut src, last, &[0x5Au8; 512]).unwrap();
    assert!(!s.cache.is_empty());
    let flushes = s.flushes;
    assert!(w.eject(&mut s));
    assert_eq!(drive(&w).eject, EjectState::Safe);
    assert_eq!(s.flushes, flushes + 1);
    assert!(s.cache.is_empty(), "the stick holds nothing unwritten once safe");
    let at = last as usize * 512;
    assert!(s.medium[at..at + 512].iter().all(|&b| b == 0x5A));
    assert_eq!(note(w.shown()).as_deref(), Some("Safe to remove NONOS32"));
    assert_eq!(w.writable(), None, "nothing is written once ejected");
    // The file is on the medium itself.
    let mut m = FakeStick::new(s.medium.clone());
    let sectors = (m.medium.len() / 512) as u64;
    let mut fat = Fat::mount(Source { stick: &mut m, sectors, generation: None }).unwrap();
    let mut back = [0u8; 64];
    let n = fat.read("/NOTES.TXT", 0, &mut back).unwrap();
    assert_eq!(&back[..n], b"plugged in, written, ejected");
}

#[test]
fn a_flush_that_fails_keeps_writes_stopped_and_says_keep_it_in() {
    let mut s = stick("fat16");
    let mut w = Watch::new(true);
    w.tick(0, &mut s);
    write_one(&mut w, &mut s, "/a.txt", b"x");
    s.flush_fails = true;
    assert!(w.eject(&mut s));
    assert_eq!(drive(&w).eject, EjectState::Failed);
    assert_eq!(
        note(w.shown()).as_deref(),
        Some("NONOS16 could not finish writing. Keep it plugged in and choose Eject again")
    );
    assert_eq!(w.writable(), None);
    s.flush_fails = false;
    assert!(w.eject(&mut s));
    assert_eq!(note(w.shown()).as_deref(), Some("Safe to remove NONOS16"));
}

#[test]
fn an_ejected_stick_stays_safe_until_pulled_and_is_not_reopened() {
    let mut s = stick("fat12");
    let mut w = Watch::new(true);
    w.tick(0, &mut s);
    w.eject(&mut s);
    let reads = s.reads;
    for t in 1..10 {
        assert!(!w.tick(t * POLL_MS, &mut s));
        assert_eq!(drive(&w).eject, EjectState::Safe);
    }
    assert_eq!(s.reads, reads);
    s.present = false;
    w.tick(10 * POLL_MS, &mut s);
    s.present = true;
    s.generation += 1;
    w.tick(11 * POLL_MS, &mut s);
    assert_eq!(drive(&w).eject, EjectState::Mounted, "plugged in again, it is in use again");
}

#[test]
fn a_write_under_a_swapped_stick_is_refused() {
    let mut s = stick("fat32");
    let mut w = Watch::new(true);
    w.tick(0, &mut s);
    let generation = w.writable().unwrap();
    s.swap(image("fat16"));
    let before = s.medium.clone();
    let sectors = (s.medium.len() / 512) as u64;
    let mut src = Source { stick: &mut s, sectors, generation: Some(generation) };
    assert!(nonos_foreign_fs::SectorsMut::write(&mut src, 100, &[7u8; 512]).is_err());
    assert!(s.cache.is_empty() && s.medium == before);
}
