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
//! L3 lets a rooted caller make both, and no other op beside them.

use crate::protocol::{
    OP_CHMOD, OP_CLOSE, OP_CLOSE_LAST, OP_COPY, OP_DIRSTAT, OP_HEALTHCHECK, OP_LIST, OP_LOCK,
    OP_MKDIR, OP_OPEN, OP_PREAD, OP_PWRITE, OP_READ, OP_READLINK, OP_RENAME, OP_RMDIR, OP_SEEK,
    OP_SETTIMES, OP_STAT, OP_SYMLINK, OP_TRUNCATE, OP_UNLINK, OP_WRITE,
};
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
    assert!(rooted_op(OP_SYMLINK) && rooted_op(OP_READLINK));
    assert!(writes(OP_SYMLINK, &pair("/toolchains/l"), norm));
    assert!(!writes(OP_READLINK, &pair("/toolchains/l"), norm));
    // A link may not stand above an owned tree, as a file may not.
    let tree = crate::vfs_store::owned::OWNED[0].path;
    let above = &tree[..tree.rfind('/').expect("a tree below /")];
    let anyone = |_: &crate::vfs_store::owned::Tree| true;
    assert!(!owned_reaches(OP_SYMLINK, &pair(above), norm, anyone));
    assert!(owned_reaches(OP_READLINK, &pair(above), norm, anyone));
}

#[test]
fn a_rooted_caller_makes_the_ops_it_made_before_and_the_two_link_ops_alone() {
    let before = [
        OP_OPEN,
        OP_STAT,
        OP_LIST,
        OP_MKDIR,
        OP_UNLINK,
        OP_RMDIR,
        OP_RENAME,
        OP_COPY,
        OP_TRUNCATE,
        OP_CHMOD,
        OP_SETTIMES,
        OP_DIRSTAT,
        OP_CLOSE,
        OP_CLOSE_LAST,
        OP_READ,
        OP_WRITE,
        OP_PREAD,
        OP_PWRITE,
        OP_SEEK,
        OP_LOCK,
        OP_HEALTHCHECK,
    ];
    let mut want = [&before[..], &[OP_SYMLINK, OP_READLINK]].concat();
    want.sort_unstable();
    let made: Vec<u16> = (0..=u16::MAX).filter(|&op| rooted_op(op)).collect();
    assert_eq!(made, want);
}
