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

//! The link ops in the gate tables: what each table says of OP_SYMLINK and
//! OP_READLINK, so neither is refused or let through by being left out.

use crate::protocol::{OP_READLINK, OP_SYMLINK};
use crate::server::reach::owned_reaches;
use crate::server::read_only::writes;
use crate::server::rooted::rooted_op;
use crate::server::scope::{scope, Scope};

fn pair(text: &str) -> Vec<u8> {
    [&[u8::try_from(text.len()).expect("a short path")][..], text.as_bytes()].concat()
}

#[test]
fn the_gate_tables_know_the_link_ops() {
    let norm = crate::normalize;
    assert_eq!(scope(OP_SYMLINK), Some(Scope::Named));
    assert_eq!(scope(OP_READLINK), Some(Scope::Named));
    assert!(!rooted_op(OP_SYMLINK) && !rooted_op(OP_READLINK));
    assert!(writes(OP_SYMLINK, &pair("/toolchains/l"), norm));
    assert!(!writes(OP_READLINK, &pair("/toolchains/l"), norm));
    // A link may not stand above an owned tree, as a file may not.
    let tree = crate::vfs_store::owned::OWNED[0].path;
    let above = &tree[..tree.rfind('/').expect("a tree below /")];
    let anyone = |_: &crate::vfs_store::owned::Tree| true;
    assert!(!owned_reaches(OP_SYMLINK, &pair(above), norm, anyone));
    assert!(owned_reaches(OP_READLINK, &pair(above), norm, anyone));
}
