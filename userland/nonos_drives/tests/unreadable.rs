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

//! A stick whose partition table, FAT or exFAT volume is cut short, loops
//! or names sizes past the drive, as nonos_foreign_fs builds them: each is
//! shown as "This drive can't be read", is never written, and is looked at
//! in a bounded number of reads. One damaged only in a folder or file
//! deeper down is found so by the read through it its look makes
//! (nonos_foreign_fs::check): it opens read-only with a line that says so,
//! is never written, and that folder or file still refuses.

#[path = "common/fake.rs"]
mod fake;
#[path = "../../nonos_foreign_fs/tests/common/hostile.rs"]
mod hostile;

use fake::FakeStick;
use hostile::{cases, load, Guard, Reach};
use nonos_drives::access::{Access, Closed, ReadOnly};
use nonos_drives::words::note;
use nonos_drives::{Shown, Watch, POLL_MS};
use nonos_foreign_fs::exfat::ExFat;
use nonos_foreign_fs::fat::Fat;
use nonos_foreign_fs::FsError;

const IMAGES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../nonos_foreign_fs/testimages");

#[test]
fn a_stick_damaged_where_its_look_reads_says_it_cannot_be_read() {
    let all: Vec<_> =
        cases(IMAGES).into_iter().filter(|c| matches!(c.reach, Reach::Look)).collect();
    assert!(all.len() >= 20, "{} cases", all.len());
    for case in all {
        let mut s = FakeStick::new(case.bytes);
        let mut w = Watch::new(true);
        w.tick(0, &mut s);
        let Shown::Drive(d) = w.shown() else { panic!("{}: {:?}", case.name, w.shown()) };
        assert!(
            matches!(d.access, Access::Closed(Closed::Unreadable(_))),
            "{}: {:?}",
            case.name,
            d.access
        );
        let line = note(w.shown()).unwrap_or_default();
        assert!(line.starts_with("This drive can't be read ("), "{}: {line}", case.name);
        assert_eq!(w.writable(), None, "{}", case.name);
        assert!(s.reads < 64, "{}: {} reads to look at it", case.name, s.reads);
        assert_eq!(s.writes, 0, "{}", case.name);
    }
}

#[test]
fn a_cannot_be_read_stick_swapped_for_a_sound_one_reads_afresh() {
    for case in cases(IMAGES).into_iter().filter(|c| matches!(c.reach, Reach::Look)).take(8) {
        let mut s = FakeStick::new(case.bytes);
        let mut w = Watch::new(true);
        w.tick(0, &mut s);
        s.swap(load(IMAGES, case.image));
        w.tick(POLL_MS, &mut s);
        let Shown::Drive(d) = w.shown() else { panic!("{}: {:?}", case.name, w.shown()) };
        assert_eq!(d.access, Access::ReadWrite, "{}", case.name);
        assert_eq!(note(w.shown()), None, "{}", case.name);
    }
}

/// The case's own question on the whole drive: the folder listed or the
/// file read at its offset.
fn ask(bytes: &[u8], reach: Reach) -> Result<(), FsError> {
    let mut dev = Guard::new(bytes.to_vec());
    let mut buf = [0u8; 512];
    if let Ok(mut v) = Fat::mount(&mut dev) {
        return match reach {
            Reach::List(path) => v.list(path).map(|_| ()),
            Reach::Read(path, at) => v.read(path, at, &mut buf).map(|_| ()),
            _ => Ok(()),
        };
    }
    let mut v = ExFat::mount(&mut dev)?;
    match reach {
        Reach::List(path) => v.list(path).map(|_| ()),
        Reach::Read(path, at) => v.read(path, at, &mut buf).map(|_| ()),
        _ => Ok(()),
    }
}

#[test]
fn a_stick_damaged_only_deeper_down_opens_read_only_and_says_why() {
    let deeper: Vec<_> = cases(IMAGES)
        .into_iter()
        .filter(|c| matches!(c.reach, Reach::List(_) | Reach::Read(..)))
        .collect();
    assert!(deeper.len() >= 4, "{} cases", deeper.len());
    for case in deeper {
        let mut s = FakeStick::new(case.bytes.clone());
        let mut w = Watch::new(true);
        w.tick(0, &mut s);
        let Shown::Drive(d) = w.shown() else { panic!("{}: {:?}", case.name, w.shown()) };
        assert!(
            matches!(d.access, Access::ReadOnly(ReadOnly::Damaged(_))),
            "{}: {:?}",
            case.name,
            d.access
        );
        let line = note(w.shown()).unwrap_or_default();
        assert!(line.starts_with("This drive is damaged: "), "{}: {line}", case.name);
        assert_eq!(w.writable(), None, "{}", case.name);
        assert_eq!(s.writes, 0, "{}", case.name);
        assert!(ask(&case.bytes, case.reach).is_err(), "{}: {:?} answered", case.name, case.reach);
    }
}
