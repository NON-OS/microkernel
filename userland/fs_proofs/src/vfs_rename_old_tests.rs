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

//! The old name of a rename asks the same read-only checks as the new one,
//! through the real handler: a read-only tree, a file in it, or a directory
//! that holds one is never moved away, with or without the replace byte, so
//! nothing can take /etc/nonos-recon aside and put another in its place.
//! The source pin in the parent module keeps the checks before the move.

use super::{send, LANDS};
use crate::files_fixture::{put, PID};
use crate::protocol::{EACCES, OP_RENAME};
use crate::store::Store;

/// /etc/nonos-recon/allowed_signers as vfs seeds it.
fn seeded() -> Store {
    let mut s = Store::new();
    for dir in ["/etc", "/etc/nonos-recon"] {
        s.mkdir(dir, 0).expect("vfs seeds the tree");
    }
    put(&mut s, LANDS, b"key");
    s
}

#[test]
fn rename_of_a_read_only_tree_or_what_holds_it_moves_nothing() {
    let cases = [(LANDS, "/x"), ("/etc/nonos-recon", "/x"), ("/etc", "/e")];
    for (old, new) in cases {
        for tail in [&[][..], &[1]] {
            let mut s = seeded();
            assert_eq!(send(&mut s, OP_RENAME, old, new, tail), EACCES, "{old} {tail:?}");
            assert!(s.exists(old) && !s.exists(new), "{old} {tail:?}");
            assert!(s.exists(LANDS), "{old} {tail:?}");
        }
    }
}

#[test]
fn rename_beside_the_read_only_tree_still_moves() {
    let mut s = seeded();
    put(&mut s, "/etc/hosts", b"127.0.0.1");
    assert_eq!(send(&mut s, OP_RENAME, "/etc/hosts", "/x", &[]), 0);
    assert!(s.exists("/x") && !s.exists("/etc/hosts") && s.exists(LANDS));
}
