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

//! A write that fails without a crash: the record on the disk stays the
//! earlier one, the failure comes back to the caller, and the next try
//! puts the list down.

use nonos_libc::disk;

use super::files::{Files, Size};
use super::found::{find, Found};
use super::keep::{keep, Fail};
use super::model::{boot, handed, path, write, At, MAX};
use crate::vfs_disk::fixture::{bytes, image, install, refs, three, Layout};

fn installed(old: &[u8]) -> disk::Image {
    let mut all = three();
    all.push((String::from(path()), old.to_vec()));
    install(&image(&refs(&all), Layout::Installer));
    disk::image()
}

#[test]
fn a_failed_write_or_persist_is_reported_and_the_old_record_stays() {
    let (old, new) = (bytes(1, 1021), bytes(2, 1021));
    for (at, fail) in [(At::Write, Fail::Write), (At::Persist, Fail::Persist)] {
        let before = installed(&old);
        let mut shell = boot();
        shell.fail = Some(at);
        let mut guard = handed(&mut shell);
        assert_eq!(keep(&mut shell, &mut guard, &new, MAX), Err(fail));
        assert_eq!(disk::image(), before, "a failed {at:?} moved the disk");
        assert_eq!(find(&mut boot(), MAX), Found::File(old.clone()), "after a failed {at:?}");
        // The next round, on the same boot: the file there is the one this
        // shell let go or half wrote, and the check is not made again.
        assert_eq!(keep(&mut shell, &mut guard, &new, MAX), Ok(()));
        assert_eq!(find(&mut boot(), MAX), Found::File(new.clone()));
    }
}

#[test]
fn a_disk_that_takes_no_write_fails_the_persist() {
    let (old, new) = (bytes(1, 1021), bytes(2, 1021));
    let before = installed(&old);
    disk::copy_only();
    assert_eq!(write(&mut boot(), &new), Err(Fail::Persist));
    assert_eq!(disk::image(), before);
}

#[test]
fn a_record_of_another_length_is_never_replaced() {
    let (old, new) = (bytes(1, 500), bytes(2, 1021));
    let before = installed(&old);
    assert_eq!(write(&mut boot(), &new), Err(Fail::Persist));
    assert_eq!(disk::image(), before, "a record of another length was written over");
    assert_eq!(find(&mut boot(), MAX), Found::File(old));
}

#[test]
fn the_copy_the_store_loaded_cannot_be_persisted_until_it_is_let_go() {
    installed(&bytes(1, 1021));
    let mut shell = boot();
    assert!(!shell.persist(), "the store persisted a file the shell did not make");
    shell.unlink();
    assert!(shell.write(&bytes(2, 1021)) && shell.persist());
}

#[test]
fn a_boot_that_keeps_nothing_leaves_the_loaded_copy_and_the_disk() {
    let old = bytes(1, 1021);
    let before = installed(&old);
    let mut shell = boot();
    shell.keeping = false;
    assert_eq!(write(&mut shell, &bytes(2, 1021)), Err(Fail::Amnesic));
    assert_eq!(shell.size(), Size::Is(1021));
    assert_eq!(disk::image(), before);
}

#[test]
fn a_truncated_or_oversized_file_on_the_disk_is_not_handed_over() {
    for (len, hands) in [(0, false), (1021, true), (MAX, true), (MAX + 1, false)] {
        installed(&bytes(3, len));
        let found = find(&mut boot(), MAX);
        assert_eq!(matches!(found, Found::File(_)), hands, "{len} bytes: {found:?}");
        assert_ne!(found, Found::Absent, "{len} bytes read as no file");
    }
}
