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

//! A mkdir of a guest goes only into a directory that is there, as mkdir(2)
//! has it: a missing parent is ENOENT and a parent that is a file ENOTDIR,
//! asked before anything is made (dirops/dirs/parent_rule.rs, make.rs).

use super::mkdir_parent::{parent_is, parent_of, Parent};

const MAKE: &str = include_str!("../../../../capsule_linux/src/linux/file/dirops/dirs/make.rs");

#[test]
fn the_parent_of_a_path_drops_its_trailing_slashes_first() {
    assert_eq!(parent_of(b"/a/b"), Some(&b"/a"[..]));
    assert_eq!(parent_of(b"/a/b/"), Some(&b"/a"[..]));
    assert_eq!(parent_of(b"/a//"), Some(&b"/"[..]));
    assert_eq!(parent_of(b"/a"), Some(&b"/"[..]));
    assert_eq!(parent_of(b"/"), None);
    assert_eq!(parent_of(b"//"), None);
}

#[test]
fn a_missing_parent_and_a_file_parent_are_refused() {
    assert_eq!(parent_is(None), Parent::Missing);
    assert_eq!(parent_is(Some((7, false))), Parent::NotDir);
    assert_eq!(parent_is(Some((0, true))), Parent::Dir);
}

#[test]
fn mkdirat_asks_the_parent_before_it_makes_anything() {
    let s: String = MAKE.split_whitespace().collect();
    let ask = s.find("matchparent_is(look(parent)){").expect("the parent is not asked");
    let made = s.find("store_name::mkdir(&key(&at))").expect("the store mkdir");
    assert!(ask < made, "the directory is made before its parent is asked");
    assert!(s.contains("Parent::NotDir=>returnerrno::fail(errno::ENOTDIR),"));
    assert!(s.contains("Parent::Missing=>returnerrno::fail(errno::ENOENT),"));
}
