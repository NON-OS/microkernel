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

//! A disk that binds after the hand-over. The store settles after its
//! wait while no disk service answers, and keeps looking; the shell hands
//! over no file, and the stick, found later, holds a kept list nobody
//! handed over. That list is never let go and never written over.

use nonos_libc::disk;

use super::files::{Files, Size};
use super::found::{find, Found};
use super::keep::{keep, Fail};
use super::model::{boot, handed, path, unbound, MAX};
use crate::vfs_disk::fixture::{bytes, image, install, refs, three, Layout};

fn stick(old: Option<&[u8]>) -> disk::Image {
    let mut all = three();
    all.extend(old.map(|o| (String::from(path()), o.to_vec())));
    install(&image(&refs(&all), Layout::Installer));
    disk::image()
}

#[test]
fn a_list_on_a_disk_that_binds_late_is_never_written_over() {
    let (old, new) = (bytes(1, 1021), bytes(2, 1021));
    let before = stick(Some(&old));
    let mut shell = unbound();
    // No disk answered: no file, and that is what the keyring is handed.
    assert_eq!(find(&mut shell, MAX), Found::Absent);
    let mut guard = handed(&mut shell);
    // A root is enrolled before the stick is in: nothing is touched, so
    // the store has no copy of the shell to keep in place of the disk one.
    assert_eq!(keep(&mut shell, &mut guard, &new, MAX), Err(Fail::Store));
    assert_eq!(shell.size(), Size::Absent, "the shell put a file in the store");
    shell.bind();
    assert_eq!(shell.size(), Size::Is(1021), "the list of the stick is in the store");
    for round in 0..3 {
        assert_eq!(keep(&mut shell, &mut guard, &new, MAX), Err(Fail::Stranger), "round {round}");
        assert_eq!(disk::image(), before, "round {round}: the unseen list was written over");
    }
    assert_eq!(find(&mut boot(), MAX), Found::File(old), "the next boot");
}

#[test]
fn a_disk_that_binds_late_with_no_list_takes_the_first_one() {
    let new = bytes(2, 1021);
    stick(None);
    let mut shell = unbound();
    let mut guard = handed(&mut shell);
    assert_eq!(keep(&mut shell, &mut guard, &new, MAX), Err(Fail::Store));
    shell.bind();
    assert_eq!(keep(&mut shell, &mut guard, &new, MAX), Ok(()));
    assert_eq!(find(&mut boot(), MAX), Found::File(new));
}

#[test]
fn a_machine_with_no_disk_writes_nothing_and_says_so_each_round() {
    let before = stick(Some(&bytes(1, 1021)));
    let mut shell = unbound();
    let mut guard = handed(&mut shell);
    for _ in 0..3 {
        assert_eq!(keep(&mut shell, &mut guard, &bytes(2, 1021), MAX), Err(Fail::Store));
    }
    assert_eq!(disk::image(), before);
}
