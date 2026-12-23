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

//! L2 of the rooted links, sender 0 beside a link (ADR 0006, the place
//! page): the gates as sent answer before any link is looked up, so another
//! run is ENOENT whether or not a link stands there; pid 0 for itself
//! removes a link, and an unknown root removes none.

use super::rooted_link_meet_tests::{send, ROOTED, UNKNOWN};
use crate::protocol::{EACCES, ENOENT, OP_READLINK, OP_STAT, OP_SYMLINK, OP_UNLINK};
use crate::store::CallerRoot::Unrooted;
use crate::tests::rooted_link_store_tests::{at, store, R, W};

#[test]
fn another_run_is_enoent_to_sender_0_link_or_none_and_no_link_is_looked_up() {
    let mut s = store();
    let other = format!("/tmp/rustc/{W}.2");
    s.mkdir(&other, 0).expect("another run");
    s.make_link(&format!("{other}/a"), "x", 77, &at(&other)).expect("its link");
    for path in [format!("{other}/a"), format!("{other}/b")] {
        assert_eq!(send(&mut s, ROOTED, OP_STAT, &[&path]), (ENOENT, false), "{path}");
    }
}

#[test]
fn pid_0_for_itself_removes_a_link_and_an_unknown_root_removes_none() {
    let mut s = store();
    s.mkdir("/tmp/u", 0).expect("/tmp/u");
    s.make_link("/tmp/u/l", "/tmp/a", 5, &Unrooted).expect("/tmp/u/l");
    assert_eq!(send(&mut s, UNKNOWN, OP_UNLINK, &["/tmp/u/l"]).0, EACCES);
    assert!(s.link_at("/tmp/u/l").is_some());
    assert_eq!(send(&mut s, 0, OP_UNLINK, &["/tmp/u/l"]).0, 0);
    assert!(s.link_at("/tmp/u/l").is_none(), "removed by the kernel");
}

#[test]
fn sender_0_makes_and_reads_no_link_for_a_rooted_pid() {
    let mut s = store();
    let (file, new) = (format!("{R}/f"), format!("{R}/new"));
    s.install_bytes(&file, 0, b"f", 0).expect("R/f");
    assert_eq!(send(&mut s, ROOTED, OP_READLINK, &[&file]).0, EACCES);
    assert_eq!(send(&mut s, ROOTED, OP_SYMLINK, &[&new, "f"]).0, EACCES);
}
