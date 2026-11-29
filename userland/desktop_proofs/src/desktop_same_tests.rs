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
//! A fresh desktop listing is adopted, and the desktop repainted, when
//! anything an icon shows has changed: a name, a kind, or a folder's count.
//! The count was not compared once, so a file made inside a folder left its
//! icon at its old count.

use alloc::string::String;
use alloc::vec::Vec;

use crate::desktop_same::same;
use crate::vfs_client::Entry;

fn e(name: &str, is_dir: bool, children: u32) -> Entry {
    Entry { name: String::from(name), is_dir, children }
}

fn desk(children: u32) -> Vec<Entry> {
    [e("workspace", true, children), e("documents", true, 0), e("readme.txt", false, 0)].into()
}

#[test]
fn a_folder_whose_count_moved_is_a_change() {
    // mkdir workspace/hello in the Terminal: same names, one more item.
    assert!(!same(&desk(0), &desk(1)));
    assert!(!same(&desk(1), &desk(0)), "and one fewer");
}

#[test]
fn the_same_listing_is_the_same() {
    assert!(same(&desk(3), &desk(3)));
    assert!(same(&[], &[]));
}

#[test]
fn a_name_kind_order_or_length_change_is_a_change() {
    let mut renamed = desk(0);
    renamed[2].name = String::from("notes.txt");
    assert!(!same(&desk(0), &renamed));
    let mut kind = desk(0);
    kind[2].is_dir = true;
    assert!(!same(&desk(0), &kind));
    let mut order = desk(0);
    order.swap(0, 1);
    assert!(!same(&desk(0), &order));
    assert!(!same(&desk(0), &desk(0)[..2]));
    assert!(!same(&[], &desk(0)));
}
