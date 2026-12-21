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

//! The writer's own refusals where the reader's tests never reach them: a
//! node with one child too many, a package with one entry too many, and a
//! tree past the wire's size through names alone, with no value to stop it.

use crate::props::wire::*;
use crate::props::wire_write::encode;

#[test]
fn one_child_or_entry_too_many_is_refused() {
    let kids = |n| Tree { children: vec![Tree::default(); n], ..Tree::default() };
    assert!(encode(&kids(MAX)).is_some());
    assert_eq!(encode(&kids(MAX + 1)), None);
    let pkg = |n| Tree {
        props: vec![Prop { name: b"p".to_vec(), val: Val::Pkg(vec![Val::Int(0); n]) }],
        ..Tree::default()
    };
    assert!(encode(&pkg(MAX)).is_some());
    assert_eq!(encode(&pkg(MAX + 1)), None);
}

#[test]
fn names_alone_cannot_carry_a_tree_past_the_wire() {
    let named = |len| Tree { name: vec![b'n'; len], ..Tree::default() };
    let wide = |len| Tree { children: vec![named(len); MAX], ..Tree::default() };
    assert!(encode(&wide(200)).is_some(), "64 children of 203 octets fit");
    assert_eq!(encode(&wide(255)), None, "64 children of 258 octets do not");
}
