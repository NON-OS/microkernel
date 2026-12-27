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

//! A pinned .deb is asked of the dated archive, then of the mirror, and the
//! first that gives it is taken (install/deb/pools.rs).

use alloc::vec::Vec;
use core::cell::RefCell;

use crate::install::deb::pools::first;

#[test]
fn the_dated_archive_is_asked_first_and_its_file_taken() {
    let asked = RefCell::new(Vec::new());
    let got = first(&["kept", "mirror"], |s| {
        asked.borrow_mut().push(*s);
        Some(*s)
    });
    assert_eq!(got, Some("kept"));
    assert_eq!(*asked.borrow(), ["kept"], "the mirror is not asked once the archive gives it");
}

#[test]
fn a_file_the_archive_lacks_comes_from_the_mirror() {
    let asked = RefCell::new(Vec::new());
    let got = first(&["kept", "mirror"], |s| {
        asked.borrow_mut().push(*s);
        (*s == "mirror").then_some(7)
    });
    assert_eq!(got, Some(7));
    assert_eq!(*asked.borrow(), ["kept", "mirror"]);
}

#[test]
fn a_file_neither_gives_is_none() {
    assert_eq!(first(&["kept", "mirror"], |_| None::<u8>), None);
    assert_eq!(first(&[] as &[&str], |_| Some(1)), None);
}
