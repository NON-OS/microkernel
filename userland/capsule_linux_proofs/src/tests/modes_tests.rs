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

//! The mode of a file no guest gave one: a file of an installed image can be
//! run, as make asks of cc before it starts it (access X_OK), and a file
//! of the family says 0644 until it is given another mode.

use crate::modes::{default_of, forget, of, renamed, set, DIR, FILE, SHARED};

const X: u32 = 0o111;

#[test]
fn a_file_of_the_shared_tree_is_a_program() {
    assert_eq!(default_of(false, false), SHARED);
    assert_eq!(default_of(false, true), SHARED);
    assert_eq!(default_of(false, false) & X, X);
}

#[test]
fn a_file_of_the_family_is_none_until_it_is_made_one() {
    assert_eq!(default_of(true, false), FILE);
    assert_eq!(default_of(true, false) & X, 0);
    assert_eq!(default_of(true, true), DIR);
}

#[test]
fn a_mode_given_goes_with_the_name() {
    set(b"/root/hello", 0o100755);
    assert_eq!(of(b"/root/hello"), Some(0o755));
    renamed(b"/root", b"/tmp/root");
    assert_eq!((of(b"/root/hello"), of(b"/tmp/root/hello")), (None, Some(0o755)));
    forget(b"/tmp/root/hello");
    assert_eq!(of(b"/tmp/root/hello"), None);
}

/// Where a file lies decides, not whether the store would let it be written:
/// an install lays an image in a part of the store that can be.
#[test]
fn stat_asks_where_the_file_lies() {
    let of = include_str!("../../../capsule_linux/src/linux/file/meta/node/path/of.rs");
    assert!(of.contains("modes::default_of(crate::linux::file::is_private(&full), is_dir)"));
}
